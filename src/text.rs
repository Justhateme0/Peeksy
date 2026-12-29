use eframe::egui::{Rect, pos2, vec2};
use windows::{
    Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
};

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub rect: Rect,
}

#[derive(Default)]
pub struct Page {
    pub lines: Vec<Vec<Word>>,
    alternate: Vec<Vec<Word>>,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub text: String,
    pub rect: Rect,
}

fn fold(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

fn same_place(a: Rect, b: Rect) -> bool {
    let common = a.intersect(b);
    common.is_positive() && common.area() > 0.6 * a.area().min(b.area())
}

impl Page {
    pub fn find(&self, query: &str) -> Vec<Hit> {
        let q = fold(&query.split_whitespace().collect::<Vec<_>>().join(" "));
        let mut found = Vec::<Hit>::new();
        if q.is_empty() {
            return found;
        }
        let english = q.chars().any(|c| c.is_ascii_alphabetic());
        let (first, second) = if english && !self.alternate.is_empty() {
            (&self.alternate, &self.lines)
        } else {
            (&self.lines, &self.alternate)
        };
        for line in first.iter().chain(second.iter()) {
            let mut plain = String::new();
            let mut ranges = Vec::new();
            for w in line {
                if !plain.is_empty() {
                    plain.push(' ');
                }
                let start = plain.len();
                plain.push_str(&fold(&w.text));
                ranges.push(start..plain.len());
            }
            for (at, _) in plain.match_indices(&q) {
                let start = ranges.partition_point(|r| r.end <= at);
                let end = ranges.partition_point(|r| r.start < at + q.len());
                if start >= end {
                    continue;
                }
                let words = &line[start..end];
                let rect = words.iter().fold(Rect::NOTHING, |r, w| r.union(w.rect));
                if !found.iter().any(|h| same_place(h.rect, rect)) {
                    found.push(Hit {
                        rect,
                        text: words
                            .iter()
                            .map(|w| w.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" "),
                    });
                }
            }
        }
        found.sort_by_key(|h| ((h.rect.center().y / 8.) as i32, h.rect.left() as i32));
        found
    }

    pub fn select(&self, area: Rect) -> (String, Vec<Rect>) {
        let click = area.width().max(area.height()) < 5.;
        let mut lines = Vec::new();
        let mut rects = Vec::new();
        for line in &self.lines {
            let mut row = Vec::new();
            for word in line {
                let common = area.intersect(word.rect);
                let inside = if click {
                    word.rect.expand(3.).contains(area.center())
                } else {
                    common.is_positive() && common.area() > word.rect.area() * 0.25
                };
                if inside {
                    row.push(word.text.as_str());
                    rects.push(word.rect);
                    if click {
                        return (word.text.clone(), rects);
                    }
                }
            }
            if !row.is_empty() {
                lines.push(row.join(" "));
            }
        }
        (lines.join("\r\n"), rects)
    }
}

fn read(engine: &OcrEngine, bitmap: &SoftwareBitmap) -> windows::core::Result<Vec<Vec<Word>>> {
    let result = engine.RecognizeAsync(bitmap)?.join()?;
    let mut lines = Vec::new();
    for line in result.Lines()? {
        let mut words = Vec::new();
        for word in line.Words()? {
            let r = word.BoundingRect()?;
            words.push(Word {
                text: word.Text()?.to_string(),
                rect: Rect::from_min_size(pos2(r.X, r.Y), vec2(r.Width, r.Height)),
            });
        }
        if !words.is_empty() {
            lines.push(words);
        }
    }
    Ok(lines)
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

pub fn recognize(
    bgra: &[u8],
    width: i32,
    height: i32,
    mode: usize,
    cancelled: impl Fn() -> bool,
) -> anyhow::Result<Page> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let _apartment = Apartment;
    let limit = OcrEngine::MaxImageDimension()? as i32;
    anyhow::ensure!(width <= limit && height <= limit, "Image too large");
    let writer = DataWriter::new()?;
    writer.WriteBytes(bgra)?;
    let bitmap = SoftwareBitmap::CreateWithAlpha(
        BitmapPixelFormat::Bgra8,
        width,
        height,
        BitmapAlphaMode::Ignore,
    )?;
    bitmap.CopyFromBuffer(&writer.DetachBuffer()?)?;
    drop(writer);

    let installed = OcrEngine::AvailableRecognizerLanguages()?;
    let mut engines = Vec::new();
    for lang in ["ru", "en"] {
        if (lang == "ru" && mode == 2) || (lang == "en" && mode == 1) {
            continue;
        }
        for item in &installed {
            if item.LanguageTag()?.to_string().split('-').next() == Some(lang) {
                engines.push(OcrEngine::TryCreateFromLanguage(&item)?);
                break;
            }
        }
    }
    if engines.is_empty() && mode == 0 {
        engines.push(OcrEngine::TryCreateFromUserProfileLanguages()?);
    }
    anyhow::ensure!(!engines.is_empty(), "Missing OCR language");
    let mut page = Page::default();
    for (i, engine) in engines.iter().enumerate() {
        if cancelled() {
            return Ok(Page::default());
        }
        let lines = read(engine, &bitmap)?;
        if i == 0 || page.lines.is_empty() {
            page.lines = lines;
        } else {
            page.alternate = lines;
            // Keep English-only labels that the first recognizer skipped.
            for line in &page.alternate {
                let missing: Vec<_> = line
                    .iter()
                    .filter(|w| {
                        w.text.chars().any(|c| c.is_ascii_alphabetic())
                            && !page
                                .lines
                                .iter()
                                .flatten()
                                .any(|other| same_place(w.rect, other.rect))
                    })
                    .cloned()
                    .collect();
                if !missing.is_empty() {
                    page.lines.push(missing);
                }
            }
            page.lines.sort_by_key(|line| line[0].rect.top() as i32);
        }
    }
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn page() -> Page {
        let line = vec![
            Word {
                text: "Ёлка".into(),
                rect: Rect::from_min_size(pos2(2., 2.), vec2(40., 12.)),
            },
            Word {
                text: "Forest".into(),
                rect: Rect::from_min_size(pos2(48., 2.), vec2(56., 12.)),
            },
        ];
        Page {
            lines: vec![line.clone()],
            alternate: vec![line],
        }
    }

    #[test]
    fn search_phrases_and_merge_overlapping_passes() {
        let hits = page().find(" ЕЛКА  foR ");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].text, "Ёлка Forest");
        assert_eq!(hits[0].rect.right(), 104.);
        assert!(page().find("   ").is_empty());
        assert_eq!(page().find("re")[0].text, "Forest");
        assert!(page().find("missing").is_empty());
    }

    #[test]
    fn point_and_area_selection() {
        assert_eq!(
            page()
                .select(Rect::from_center_size(pos2(17., 8.), vec2(1., 1.)))
                .0,
            "Ёлка"
        );
        assert_eq!(page().select(Rect::EVERYTHING).0, "Ёлка Forest");
        assert!(
            page()
                .select(Rect::from_min_max(pos2(0., 18.), pos2(108., 50.)))
                .0
                .is_empty()
        );
    }
}

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    All,
    App,
    File,
    Music,
    Folder,
}

pub struct Item {
    pub name: String,
    pub path: PathBuf,
    pub kind: Kind,
    key: String,
    modified: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: usize,
    pub palette: usize,
    pub mode: usize,
    pub motion: usize,
    pub blur: usize,
    pub shortcut: usize,
    pub screen_key: usize,
    pub ocr: usize,
    pub folders: Vec<PathBuf>,
    pub apps: bool,
}

fn known(id: windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).ok()?;
        let path = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0.cast()));
        path
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: 0,
            palette: 0,
            mode: 0,
            motion: 1,
            blur: 2,
            shortcut: 0,
            screen_key: 0,
            ocr: 0,
            apps: true,
            folders: [
                FOLDERID_Desktop,
                FOLDERID_Downloads,
                FOLDERID_Documents,
                FOLDERID_Music,
                FOLDERID_Pictures,
                FOLDERID_Videos,
            ]
            .into_iter()
            .filter_map(known)
            .collect(),
        }
    }
}

impl Settings {
    fn path() -> Option<PathBuf> {
        known(FOLDERID_LocalAppData).map(|p| p.join("Peeksy").join("settings.json"))
    }
    pub fn load() -> Self {
        let mut s: Self = Self::path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        s.language = s.language.min(2);
        s.mode = s.mode.min(2);
        s.motion = s.motion.min(2);
        s.blur = s.blur.min(3);
        s.palette = s.palette.min(5);
        s.shortcut = s.shortcut.min(3);
        s.screen_key = s.screen_key.min(3);
        s.ocr = s.ocr.min(2);
        s
    }
    pub fn save(&self) -> anyhow::Result<()> {
        let p = Self::path().ok_or_else(|| anyhow::anyhow!("LocalAppData"))?;
        fs::create_dir_all(p.parent().unwrap())?;
        let temp = p.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, p)?;
        Ok(())
    }
    pub fn ru(&self) -> bool {
        self.language == 1
            || (self.language == 0 && unsafe { GetUserDefaultUILanguage() } & 0x3ff == 25)
    }
}

fn normalized(s: &str) -> String {
    s.to_lowercase().replace('ё', "е")
}

fn classify(path: &Path, directory: bool, apps: bool) -> Option<Kind> {
    if directory {
        return (!apps).then_some(Kind::Folder);
    }
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    match ext.as_str() {
        "lnk" | "appref-ms" => Some(Kind::App),
        "url" if apps => Some(Kind::App),
        _ if apps => None,
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "aac" | "m4a" | "wma" | "aif" | "aiff"
        | "alac" => Some(Kind::Music),
        "tmp" | "crdownload" | "part" => None,
        _ => Some(Kind::File),
    }
}

pub const CAP: usize = 250_000;
pub fn scan(cfg: &Settings, cancelled: impl Fn() -> bool) -> Vec<Item> {
    let mut result = Vec::new();
    let mut visited = HashSet::new();
    let mut pending: Vec<_> = cfg.folders.iter().map(|p| (p.clone(), false)).collect();
    if cfg.apps {
        pending.extend(
            [FOLDERID_Programs, FOLDERID_CommonPrograms]
                .into_iter()
                .filter_map(known)
                .map(|p| (p, true)),
        );
    }
    while let Some((folder, apps)) = pending.pop() {
        if cancelled() {
            return Vec::new();
        }
        if !visited.insert(folder.to_string_lossy().to_lowercase()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            if cancelled() {
                return Vec::new();
            }
            let Ok(meta) = entry.metadata() else { continue };
            // Skip hidden/system entries, junctions and offline placeholders.
            if meta.file_attributes() & (0x2 | 0x4 | 0x400 | 0x1000) != 0 {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let key = normalized(&name);
            if name.starts_with('.')
                || name.starts_with('~')
                || matches!(
                    key.as_str(),
                    "desktop.ini"
                        | "thumbs.db"
                        | "node_modules"
                        | "target"
                        | "__pycache__"
                        | "$recycle.bin"
                        | "appdata"
                )
            {
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                pending.push((path.clone(), apps));
            }
            let Some(kind) = classify(&path, meta.is_dir(), apps) else {
                continue;
            };
            if kind == Kind::App
                && (!cfg.apps || key.contains("uninstall") || key.contains("удаление"))
            {
                continue;
            }
            let name = if kind == Kind::App {
                path.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            } else {
                name
            };
            result.push(Item {
                key: normalized(&name),
                path,
                kind,
                name,
                modified: meta.last_write_time(),
            });
            if result.len() >= CAP {
                break;
            }
        }
        if result.len() >= CAP {
            break;
        }
    }
    result.sort_unstable_by_key(|i| std::cmp::Reverse(i.modified));
    let mut seen = HashSet::new();
    result.retain(|i| i.kind != Kind::App || seen.insert(i.key.clone()));
    result
}

pub fn search(items: &[Item], filter: Kind, q: &str) -> Vec<usize> {
    let query = normalized(q.trim());
    let terms: Vec<_> = query.split_whitespace().collect();
    let mut hits = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if filter != Kind::All
            && filter != item.kind
            && !(filter == Kind::File && item.kind == Kind::Folder)
        {
            continue;
        }
        if query.is_empty() {
            hits.push((0, i));
        } else if terms.iter().all(|term| item.key.contains(term)) {
            let score = if item.key == query {
                0
            } else if item.key.starts_with(&query) {
                1
            } else if item.key.contains(&query) {
                2
            } else {
                3
            };
            hits.push((score, i));
        }
    }
    if !query.is_empty() {
        hits.sort_unstable();
    }
    hits.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_types_and_rank() {
        let item = |name: &str, kind| Item {
            name: name.into(),
            kind,
            path: name.into(),
            key: normalized(name),
            modified: 0,
        };
        let items = [
            item("My Demo.mp3", Kind::Music),
            item("Demo.doc", Kind::File),
            item("Demo", Kind::App),
        ];
        assert_eq!(search(&items, Kind::All, "DEMO"), [2, 1, 0]);
        assert_eq!(search(&items, Kind::Music, "mp3 my"), [0]);
        assert!(search(&items, Kind::App, "mp3").is_empty());
        assert_eq!(
            classify(Path::new("Track.WAV"), false, false),
            Some(Kind::Music)
        );
        assert_eq!(
            classify(Path::new("Code.lnk"), false, true),
            Some(Kind::App)
        );
    }
}

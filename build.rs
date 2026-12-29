use std::{env, fs::File, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=peeksy.rc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut icon = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let mut pixels = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let mut rgba = [0u32; 4];
                for j in 0..4 {
                    for i in 0..4 {
                        let x = (x as f32 + (i as f32 + 0.5) / 4.) * 2. / size as f32 - 1.;
                        let y = (y as f32 + (j as f32 + 0.5) / 4.) * 2. / size as f32 - 1.;
                        if x.hypot(y) > 0.918 + 0.075 * (10. * y.atan2(x)).cos() {
                            continue;
                        }
                        let c = if (x - 0.18).hypot(y + 0.13) < 0.091 {
                            [243, 255, 209]
                        } else if (x - 0.088).hypot(y) < 0.23 {
                            [198, 240, 133]
                        } else if (x / 0.61).hypot(y / 0.405) < 1. {
                            [26, 42, 29]
                        } else {
                            [198, 240, 133]
                        };
                        for k in 0..3 {
                            rgba[k] += c[k];
                        }
                        rgba[3] += 1;
                    }
                }
                let n = rgba[3].max(1);
                pixels.extend_from_slice(&[
                    (rgba[0] / n) as u8,
                    (rgba[1] / n) as u8,
                    (rgba[2] / n) as u8,
                    (rgba[3] * 255 / 16) as u8,
                ]);
            }
        }
        let image = ico::IconImage::from_rgba_data(size, size, pixels);
        icon.add_entry(ico::IconDirEntry::encode(&image).unwrap());
    }
    let path = out.join("peeksy.ico");
    icon.write(File::create(&path).unwrap()).unwrap();
    let rc = std::fs::read_to_string("peeksy.rc")
        .unwrap()
        .replace("peeksy.ico", &path.to_string_lossy().replace('\\', "/"));
    std::fs::write(out.join("icon.rc"), rc).unwrap();
    embed_resource::compile(out.join("icon.rc"), embed_resource::NONE)
        .manifest_required()
        .unwrap();
}

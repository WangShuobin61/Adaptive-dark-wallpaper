//! Generate a multi-size Windows icon from the same two shapes as the GPUI logo.
use std::{env, fs, path::PathBuf, process::Command};
fn dword(b: &mut Vec<u8>, value: u32) {
    b.extend(value.to_le_bytes());
}
fn icon() -> Vec<u8> {
    let sizes = [16u32, 24, 32, 48, 64, 128];
    let mut header = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut pixels = Vec::new();
    for n in sizes {
        let mask = n.div_ceil(32) * 4 * n;
        header.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        dword(&mut header, 40 + n * n * 4 + mask);
        dword(
            &mut header,
            6 + 16 * sizes.len() as u32 + pixels.len() as u32,
        );
        for v in [40, n, 2 * n, 0x00200001, 0, n * n * 4, 0, 0, 0, 0] {
            dword(&mut pixels, v);
        }
        for y in (0..n).rev() {
            for x in 0..n {
                let mut color = [0u32; 4];
                for yy in 0..4 {
                    for xx in 0..4 {
                        let a = (x as f32 + (xx as f32 + 0.5) / 4.) / n as f32;
                        let b = (y as f32 + (yy as f32 + 0.5) / 4.) / n as f32;
                        let circle =
                            |x: f32, y: f32, r: f32| (a - x).powi(2) + (b - y).powi(2) < r * r;
                        let rgb = if circle(0.76, 0.29, 0.125) {
                            [80, 185, 252]
                        } else if circle(0.48, 0.51, 0.41) && !circle(0.68, 0.33, 0.36) {
                            [197, 221, 108]
                        } else if (a - 0.5).powi(6) + (b - 0.5).powi(6) < 0.49f32.powi(6) {
                            [38, 28, 17]
                        } else {
                            continue;
                        };
                        for k in 0..3 {
                            color[k] += rgb[k];
                        }
                        color[3] += 1;
                    }
                }
                let count = color[3].max(1);
                pixels.extend([
                    (color[0] / count) as u8,
                    (color[1] / count) as u8,
                    (color[2] / count) as u8,
                    (color[3] * 255 / 16) as u8,
                ]);
            }
        }
        pixels.resize(pixels.len() + mask as usize, 0);
    }
    header.extend(pixels);
    header
}
fn main() {
    println!("cargo:rerun-if-changed=../../assets/build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.replace('.', ",");
    let description = match env!("CARGO_PKG_NAME") {
        "adc-lite" => "AutomaticDarkColor Lite",
        "adc-engine" => "AutomaticDarkColor Worker",
        _ => "AutomaticDarkColor",
    };
    fs::write(dir.join("app.ico"), icon()).unwrap();
    let script = format!(
        r#"1 ICON "app.ico"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "{description}\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "ProductName", "AutomaticDarkColor\0"
   VALUE "ProductVersion", "{version}\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
    );
    fs::write(dir.join("app.rc"), script).unwrap();
    let status = Command::new("rc.exe")
        .current_dir(&dir)
        .args(["/nologo", "/fo", "app.res", "app.rc"])
        .status()
        .expect("Use the x64 Developer PowerShell with Windows SDK rc.exe");
    assert!(status.success());
    println!(
        "cargo:rustc-link-arg-bins={}",
        dir.join("app.res").display()
    );
}

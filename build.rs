use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("cymatix.rc");
    let res_path = out_dir.join("cymatix.res");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_dir.join("assets").join("icon.ico");
    let icon_str = icon_path.to_string_lossy().replace('\\', "/");

    let rc_content = format!("1 ICON \"{}\"\n", icon_str);
    std::fs::write(&rc_path, rc_content).ok();

    let windres = if env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default() == "gnu" {
        "x86_64-w64-mingw32-windres"
    } else {
        "rc.exe"
    };

    if windres == "x86_64-w64-mingw32-windres" {
        if let Ok(status) = Command::new(windres)
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res_path)
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg={}", res_path.display());
            }
        }
    }
}

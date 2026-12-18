fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        ensure_gtk_layer_shell_link();
    }
    tauri_build::build()
}

fn ensure_gtk_layer_shell_link() {
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let multiarch = match arch.as_str() {
        "x86_64" => "x86_64-linux-gnu",
        "aarch64" => "aarch64-linux-gnu",
        _ => "",
    };
    let mut dirs = Vec::new();
    if let Some(paths) = std::env::var_os("LIBRARY_PATH") {
        dirs.extend(std::env::split_paths(&paths));
    }
    if !multiarch.is_empty() {
        dirs.push(std::path::PathBuf::from(format!("/usr/lib/{multiarch}")));
        dirs.push(std::path::PathBuf::from(format!("/lib/{multiarch}")));
    }
    dirs.extend([
        std::path::PathBuf::from("/usr/lib64"),
        std::path::PathBuf::from("/usr/lib"),
        std::path::PathBuf::from("/usr/local/lib"),
    ]);
    if dirs.iter().any(|d| d.join("libgtk-layer-shell.so").exists()) {
        return;
    }
    let Some(soname) = dirs
        .into_iter()
        .map(|d| d.join("libgtk-layer-shell.so.0"))
        .find(|p| p.exists())
    else {
        return;
    };
    let Some(out_dir) = std::env::var_os("OUT_DIR").map(std::path::PathBuf::from) else {
        return;
    };
    let link = out_dir.join("libgtk-layer-shell.so");
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    if std::os::unix::fs::symlink(&soname, &link).is_ok() {
        println!("cargo:rustc-link-search=native={}", out_dir.display());
    }
}

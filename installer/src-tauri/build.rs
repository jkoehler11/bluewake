fn main() {
    // The disc is prepared by the same code as in the game itself, so that both always make the same files.
    let root = std::path::Path::new("../..");
    let importer = root.join("apple/ios/src/disc_import.c");
    println!("cargo:rerun-if-changed={}", importer.display());
    let mut c = cc::Build::new();
    c.file(&importer).include(root.join("apple/ios/src")).warnings(false);
    let windows = std::env::var("CARGO_CFG_WINDOWS").is_ok();
    if windows {
        let compat = root.join("windows/compat");
        // Forced in, as the game's own Windows build does.
        c.include(&compat).include(compat.join("include")).file(compat.join("bw_posix_compat.c"));
        c.flag(format!("/FI{}", compat.join("bw_posix_compat.h").display()));
        println!("cargo:rustc-link-lib=bcrypt");
    }
    c.compile("disc_import");

    let mut a = tauri_build::Attributes::new();
    if windows {
        // With UTF-8 as its code page the importer finds discs whose path has other letters too.
        a = a.windows_attributes(tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest")));
    }
    tauri_build::try_build(a).expect("tauri's build step");
}

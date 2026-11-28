const MANIFEST_PATH: &str = "assets/app.manifest.xml";

fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={MANIFEST_PATH}");

    embed_windows_resources();
}

fn embed_windows_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let description =
            std::env::var("CARGO_PKG_DESCRIPTION").expect("CARGO_PKG_DESCRIPTION is not set");

        winresource::WindowsResource::new()
            .set_manifest_file(MANIFEST_PATH)
            .set("FileDescription", &description)
            .compile()
            .expect("Failed to compile Windows resources");
    }
}

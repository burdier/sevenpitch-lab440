fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=src/editor/launcher.m");
        cc::Build::new()
            .file("src/editor/launcher.m")
            .flag("-fobjc-arc")
            .compile("lab440_launcher");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
}

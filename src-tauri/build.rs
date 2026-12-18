fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "ios" {
        println!("cargo:rerun-if-changed=ios_bridge.m");
        cc::Build::new()
            .file("ios_bridge.m")
            .flag("-fobjc-arc")
            .compile("santweb_ios_bridge");
        println!("cargo:rustc-link-lib=framework=UIKit");
        println!("cargo:rustc-link-lib=framework=WebKit");
        println!("cargo:rustc-link-lib=framework=Foundation");
    } else if target_os == "macos" {
        println!("cargo:rerun-if-changed=macos_media.m");
        cc::Build::new()
            .file("macos_media.m")
            .flag("-fobjc-arc")
            .compile("santweb_macos_media");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
        println!("cargo:rustc-link-lib=framework=WebKit");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }
    tauri_build::build()
}

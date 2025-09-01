fn link_library(lib: &str) {
    if let Some(lib_path_from_env) = std::env::var_os(lib.to_uppercase() + "_LIBRARY_PATH") {
        println!("cargo::rustc-link-search={}", lib_path_from_env.display());
    } else if let Ok(pkg_config_info) = pkg_config::Config::new().probe(lib) {
        for lib_path in pkg_config_info.link_paths {
            println!("cargo::rustc-link-search={}", lib_path.display());
        }
    } else {
        // rely on default paths
    }
    println!("cargo:rustc-link-lib={lib}");
}

fn main() {
    link_library("freetype");
    link_library("harfbuzz");
    // NOTE: fontconfig is linked to in subrandr's `build.rs` so that it can
    //       be made conditional on its default platform feature logic.

    if std::env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32"
        && std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "wasi"
    {
        println!("cargo:rustc-link-lib=setjmp");
    }
}

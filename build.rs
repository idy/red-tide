use std::{env, path::PathBuf};

fn configured_path(key: &str) -> PathBuf {
    println!("cargo:rerun-if-env-changed={key}");
    PathBuf::from(env::var_os(key).unwrap_or_else(|| panic!("Use ./scripts/dev.sh to set {key}")))
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_GIZLET_OS").is_some() {
        assert_eq!(env::var("TARGET").unwrap(), "aarch64-unknown-linux-gnu");
        let runtime = configured_path("GIZLET_RAYLIB_LIB");
        let library = runtime.join("libraylib.so");
        assert!(library.is_file(), "Missing {}", library.display());
        println!("cargo:rerun-if-changed={}", library.display());
        println!("cargo:rustc-link-search=native={}", runtime.display());
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("emscripten") {
        let sdk = configured_path("RED_TIDE_INPUT_SDK");
        let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
        for library in [sdk.join("emscripten.js"), project.join("web/runtime.js")] {
            println!("cargo:rerun-if-changed={}", library.display());
            println!("cargo:rustc-link-arg=--js-library");
            println!("cargo:rustc-link-arg={}", library.display());
        }
        for setting in [
            "USE_GLFW=3",
            "MIN_WEBGL_VERSION=2",
            "MAX_WEBGL_VERSION=2",
            "GL_ENABLE_GET_PROC_ADDRESS=1",
            "STACK_SIZE=8388608",
            "ALLOW_MEMORY_GROWTH=1",
            "ENVIRONMENT=web",
            "MODULARIZE=1",
            "EXPORT_ES6=1",
            "FORCE_FILESYSTEM=1",
            "EXPORTED_RUNTIME_METHODS=FS_createPath,FS_createDataFile,addRunDependency,removeRunDependency",
        ] {
            println!("cargo:rustc-link-arg=-s{setting}");
        }
    }
}

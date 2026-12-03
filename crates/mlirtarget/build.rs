//! `MLIRUNO_PLUGIN_ABI`: what a plugin library must have been built with to be loaded by a
//! program on this build of the crate (`plugin::load`). Rust has no stable ABI, so a plugin's
//! types and trait objects only match the host's under the same compiler, target, crate version
//! and features: the string names all four.

use std::process::Command;

fn main() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = Command::new(&rustc).arg("-V").output().ok().and_then(|o| String::from_utf8(o.stdout).ok()).map_or_else(|| "rustc ?".into(), |v| v.trim().to_owned());
    let target = std::env::var("TARGET").unwrap_or_default();
    let crate_version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    // What changes the types a plugin and its host share; `cli` (the command line's allocator) and
    // `default` do not.
    let mut features: Vec<String> = std::env::vars().filter_map(|(k, _)| k.strip_prefix("CARGO_FEATURE_").map(str::to_owned)).filter(|f| f != "CLI" && f != "DEFAULT").collect();
    features.sort();
    println!("cargo:rustc-env=MLIRUNO_PLUGIN_ABI=mlirtarget {crate_version}; {version}; {target}; {}", features.join(","));
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
}

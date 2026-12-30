//! Puts the built-in content (`assets/`) inside a release build, so the program works as one file.
//!
//! A debug build reads `assets/` where it is, so that each test program does not carry a copy.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=assets");
    let assets = Path::new(&env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets");
    let mut files = Vec::new();
    if env::var("PROFILE").is_ok_and(|profile| profile == "release") {
        list(&assets, &mut files);
        // The icons are in the program already (src/app/icons.rs), not read from the disk.
        files.retain(|file| !file.starts_with(assets.join("Icons")));
        files.sort();
    }
    // FNV-1a over names and contents: it only has to change when the content does.
    let mut print: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |bytes: &[u8]| {
        for byte in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            print = (print ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    let mut entries = String::new();
    for file in &files {
        let parts = file.strip_prefix(&assets).unwrap().iter();
        let name = parts.map(|part| part.to_str().expect("a file name in assets is not UTF-8"));
        let name = name.collect::<Vec<_>>().join("/");
        add(name.as_bytes());
        add(&fs::read(file).unwrap());
        let path = file.to_str().expect("the path of assets is not UTF-8");
        writeln!(entries, "    ({name:?}, include_bytes!({path:?})),").unwrap();
    }
    let code = format!("Bundle {{ fingerprint: \"{print:016x}\", files: &[\n{entries}] }}\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("builtin_content.rs");
    fs::write(out, code).unwrap();
}

/// The files in this folder and those under it, without hidden ones.
fn list(folder: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for path in entries.map(|entry| entry.unwrap().path()) {
        if path.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.')) {
            continue;
        }
        if path.is_dir() {
            list(&path, into);
        } else {
            into.push(path);
        }
    }
}

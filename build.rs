//! Generates the compiled-in frame table (`$OUT_DIR/frames.rs`).
//!
//! `frames/` is created per user by `setup.sh` / `setup.ps1` and is not part
//! of the repository. When it is present its `frame_NNN.txt` files are
//! compiled in, exactly as before. Without it (a fresh clone, CI), the
//! placeholder frames in `frames.default/` are used so the crate still builds.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const USER_DIR: &str = "frames";
const DEFAULT_DIR: &str = "frames.default";

/// `frame_NNN.txt` files sorted by number. As in setup.sh and the runtime
/// preset loader, `frame_000.txt` is skipped when later frames exist.
fn frame_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(u32, PathBuf)> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let name = e.file_name();
                    let digits = name
                        .to_str()?
                        .strip_prefix("frame_")?
                        .strip_suffix(".txt")?;
                    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                        return None;
                    }
                    Some((digits.parse().ok()?, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    if files.len() > 1 && files[0].0 == 0 {
        files.remove(0);
    }
    files.into_iter().map(|(_, p)| p).collect()
}

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let user = root.join(USER_DIR);
    let fallback = root.join(DEFAULT_DIR);

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={DEFAULT_DIR}");

    let mut files = Vec::new();
    if user.is_dir() {
        println!("cargo:rerun-if-changed={USER_DIR}");
        files = frame_files(&user);
        if files.is_empty() {
            println!("cargo:warning={USER_DIR}/ has no frame_NNN.txt files; using {DEFAULT_DIR}/");
        }
    }
    // Without frames/ there is nothing to watch for it, so cargo is not told
    // when it appears: setup.sh / setup.ps1 touch build.rs after generating it.
    if files.is_empty() {
        files = frame_files(&fallback);
        assert!(
            !files.is_empty(),
            "no frames found in {USER_DIR}/ or {DEFAULT_DIR}/"
        );
    }

    let mut out = format!("const ANIMATE_FRAMES_STR: [&str; {}] = [\n", files.len());
    for f in &files {
        let path = f.to_str().expect("frame path must be valid UTF-8");
        out.push_str(&format!("    include_str!({path:?}),\n"));
    }
    out.push_str("];\n");

    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("frames.rs");
    if fs::read_to_string(&dest).ok().as_deref() != Some(out.as_str()) {
        fs::write(&dest, out).expect("write frames.rs");
    }
}

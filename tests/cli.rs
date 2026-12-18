//! End-to-end checks of the built binary that need no terminal.

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn run(args: &[&str], presets_dir: &str) -> Output {
    // setup.sh renames the package, so look the binary up by package name.
    Command::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))))
        .args(args)
        .env("CUSTOMSAY_PRESETS_DIR", fixtures().join(presets_dir))
        .output()
        .expect("run customsay")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn presets_lists_all_with_import_state() {
    let out = run(&["presets"], "empty-root");
    assert!(out.status.success());
    let s = text(&out.stdout);
    assert!(s.contains("custom [default]"), "{s}");
    assert!(s.contains("yisang"), "{s}");
    assert!(s.contains("not imported"), "{s}");

    let s = text(&run(&["presets"], "root").stdout);
    assert!(s.contains("imported ("), "{s}");
}

#[test]
fn missing_imported_preset_fails_with_instructions() {
    for args in [&["--preset", "yisang", "say", "hi"][..], &["animate", "--preset", "yisang"]] {
        let out = run(args, "empty-root");
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let err = text(&out.stderr);
        assert!(err.contains("preset 'yisang' has no frames"), "{err}");
        assert!(err.contains("not bundled"), "{err}");
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn unknown_preset_and_bad_frames_dir_fail() {
    let out = run(&["--preset", "nope", "animate"], "root");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("unknown preset 'nope'"));

    let missing = fixtures().join("does-not-exist");
    let out = run(&["--frames", missing.to_str().unwrap(), "animate"], "root");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("cannot read"));
}

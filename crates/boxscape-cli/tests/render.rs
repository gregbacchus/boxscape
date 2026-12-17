//! Production PNG file and pipe contracts (INV-D1, INV-I1, INV-C4).
#![allow(clippy::unwrap_used, clippy::pedantic)]
use assert_cmd::cargo::cargo_bin_cmd;
const DOC: &str = "boxscape: \"0.1\"\ncanvas:\n  size: [100, 60]\nelements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    class:\n      - blue\n    text: Hi\n";
#[test]
fn file_matches_stdout_and_uses_the_actual_theme() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("diagram.png");
    cargo_bin_cmd!("boxscape")
        .args(["render", "-", "-o"])
        .arg(&out)
        .write_stdin(DOC)
        .assert()
        .success()
        .stdout("");
    let bytes = std::fs::read(out).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let image = image::load_from_memory(&bytes).unwrap().into_rgba8();
    assert_eq!(image.dimensions(), (100, 60));
    assert_eq!(image.get_pixel(12, 20).0, [219, 234, 254, 255]);
    assert_eq!(image.get_pixel(0, 0).0, [255; 4]);
    cargo_bin_cmd!("boxscape")
        .args(["render", "-"])
        .write_stdin(DOC)
        .assert()
        .success()
        .stdout(bytes);
}
#[test]
fn invalid_and_huge_diagrams_do_not_write() {
    for (input, exit) in [
        ("boxscape: \"0.1\"\nunknown: 2\n", 3),
        ("boxscape: \"0.1\"\ncanvas:\n  size: [50000, 50000]\n", 5),
    ] {
        let r = cargo_bin_cmd!("boxscape")
            .args(["render", "-", "--format", "json"])
            .write_stdin(input)
            .assert()
            .code(exit)
            .stdout("");
        let v: serde_json::Value = serde_json::from_slice(&r.get_output().stderr).unwrap();
        assert!(v["diagnostics"][0]["hint"].is_string());
    }
}

#[test]
fn default_theme_replaces_the_stack_and_keeps_inline_styles() {
    let doc = "boxscape: \"0.1\"\ntheme:\n  - boxscape/night@1\ncanvas:\n  size: [100, 60]\nelements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [80, 40]\n    style:\n      fill: \"#123456\"\n";
    let png = |extra: &[&str]| {
        let result = cargo_bin_cmd!("boxscape")
            .args(["render", "-"])
            .args(extra)
            .write_stdin(doc)
            .assert()
            .success();
        image::load_from_memory(&result.get_output().stdout)
            .unwrap()
            .into_rgba8()
    };
    let authored = png(&[]);
    let base = png(&["--default-theme"]);
    assert_eq!(authored.get_pixel(99, 59).0, [15, 23, 42, 255]);
    assert_eq!(base.get_pixel(99, 59).0, [255; 4]);
    assert_eq!(base.get_pixel(40, 20).0, [18, 52, 86, 255]);
    assert_eq!(authored.get_pixel(40, 20), base.get_pixel(40, 20));
}

#[cfg(unix)]
#[test]
fn a_local_theme_cannot_follow_a_link_outside_the_input_directory() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("escape.theme.yaml")).unwrap();
    let diagram = dir.path().join("input.boxscape.yaml");
    std::fs::write(
        &diagram,
        "boxscape: \"0.1\"\ntheme:\n  - ./escape.theme.yaml\n",
    )
    .unwrap();
    let out = dir.path().join("output.png");
    let result = cargo_bin_cmd!("boxscape")
        .arg("render")
        .arg(&diagram)
        .arg("-o")
        .arg(&out)
        .assert()
        .code(3);
    let report: serde_json::Value = serde_json::from_slice(&result.get_output().stderr).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "ref.unresolved_external");
    assert!(!out.exists());
}

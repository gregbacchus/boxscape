//! INV-D1, INV-Q4. Exercise the actual CLI file path and let Insta manage PNG approvals.
#![allow(clippy::unwrap_used, clippy::pedantic, clippy::print_stderr)]
use assert_cmd::cargo::cargo_bin_cmd;
use image::{RgbaImage, imageops};
use std::{fs, path::Path};

/// Dify compares equal extents. Pad both sides so growth and shrinkage are visible too.
fn difference(expected: &Path, actual: &Path, output: &Path) {
    let a = image::open(expected).unwrap().into_rgba8();
    let b = image::open(actual).unwrap().into_rgba8();
    let (w, h) = (a.width().max(b.width()), a.height().max(b.height()));
    if a.dimensions() != b.dimensions() {
        eprintln!(
            "Image size changed from {:?} to {:?}.",
            a.dimensions(),
            b.dimensions()
        );
    }
    let pad = |img: RgbaImage| {
        if img.dimensions() == (w, h) {
            return img;
        }
        let mut frame = RgbaImage::from_pixel(w, h, image::Rgba([255, 0, 255, 255]));
        imageops::replace(&mut frame, &img, 0, 0);
        frame
    };
    if let Some((count, diff)) =
        dify::diff::get_results(pad(a), pad(b), 0., false, Some(0.2), &None, &None)
    {
        diff.save(output).unwrap();
        eprintln!("{count} pixels changed. Open {}", output.display());
    }
}

fn snapshot(input: &Path, relative: &Path, default: bool) {
    let variant = if default { "default" } else { "authored" };
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = Path::new("snapshots")
        .join(variant)
        .join(relative.parent().unwrap());
    let name = relative
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_suffix(".boxscape.yaml")
        .unwrap();
    let baseline = manifest
        .join("tests")
        .join(&dir)
        .join(format!("{name}.snap.png"));
    let artifacts = manifest
        .join("../../target/visual-diffs")
        .join(variant)
        .join(relative.parent().unwrap())
        .join(name);
    let temp = tempfile::tempdir().unwrap();
    let actual = temp.path().join("actual.png");
    let mut cmd = cargo_bin_cmd!("boxscape");
    cmd.arg("render").arg(input).arg("-o").arg(&actual);
    if default {
        cmd.arg("--default-theme");
    }
    cmd.assert().success();
    assert!(
        baseline.exists(),
        "Missing snapshot baseline: {}",
        baseline.display()
    );
    let expected = image::open(&baseline).unwrap().into_rgba8();
    let rendered = image::open(&actual).unwrap().into_rgba8();
    if expected.dimensions() != rendered.dimensions() || expected.as_raw() != rendered.as_raw() {
        fs::create_dir_all(&artifacts).unwrap();
        fs::copy(&baseline, artifacts.join("expected.png")).unwrap();
        fs::copy(&actual, artifacts.join("actual.png")).unwrap();
        difference(&baseline, &actual, &artifacts.join("diff.png"));
        assert!(
            expected.dimensions() == rendered.dimensions()
                && expected.as_raw() == rendered.as_raw(),
            "Rendered image did not match baseline for '{}'. See {}",
            name,
            artifacts.display()
        );
    }
}

#[test]
fn example_pngs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .canonicalize()
        .unwrap();
    insta::glob!(&root, "**/*.boxscape.yaml", |input| {
        let relative = input.strip_prefix(&root).unwrap();
        snapshot(input, relative, true);
        let parsed = boxscape_core::model::from_node::read(
            &boxscape_core::parse(&fs::read(input).unwrap(), &Default::default()).node,
            &Default::default(),
        );
        if parsed
            .diagram
            .unwrap()
            .theme
            .iter()
            .any(|theme| theme != boxscape_core::theme::BASE)
        {
            snapshot(input, relative, false);
        }
    });
}

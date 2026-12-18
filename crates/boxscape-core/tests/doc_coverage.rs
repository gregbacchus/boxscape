//! INV-Q5: every property, enum value, diagnostic code, anchor, marker, style property and built-in
//! token has a reference entry in the website reference pages, and (where it can be exemplified) is used
//! by at least one example under `examples/`. Examples themselves are executed by `conformance.rs`.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use boxscape_core::diag::code;
use boxscape_core::model::attachment::Anchor;
use boxscape_core::model::connector::{Jumps, Marker, RouteStyle, Side};
use boxscape_core::theme::{self, style};
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn reference() -> String {
    let dir = root().join("website/src/content/docs/format/reference");
    let mut all = String::new();
    for e in std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run `cargo xtask docs`", dir.display()))
    {
        let p = e.unwrap().path();
        if p.file_name().is_some_and(|n| n != "examples.md") {
            all.push_str(&std::fs::read_to_string(p).unwrap());
        }
    }
    all
}

fn examples() -> String {
    fn walk(dir: &Path, out: &mut String) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.to_string_lossy().ends_with(".boxscape.yaml")
                || p.to_string_lossy().ends_with(".theme.yaml")
            {
                out.push_str(&std::fs::read_to_string(p).unwrap());
                out.push('\n');
            }
        }
    }
    let mut s = String::new();
    walk(&root().join("examples"), &mut s);
    s
}

fn word_in(hay: &str, needle: &str) -> bool {
    hay.match_indices(needle).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let after = hay[i + needle.len()..].chars().next();
        let part =
            |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        !part(before) && !part(after)
    })
}

fn schema(file: &str) -> Value {
    let (_, text) = boxscape_core::schema::all()
        .into_iter()
        .find(|(n, _)| *n == file)
        .unwrap();
    serde_json::from_str(&text).unwrap()
}

/// (property names, enum values) found anywhere in a schema.
fn vocabulary(v: &Value, props: &mut BTreeSet<String>, enums: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            if let Some(Value::Object(p)) = m.get("properties") {
                props.extend(p.keys().cloned());
            }
            if let Some(Value::String(c)) = m.get("const") {
                enums.insert(c.clone());
            }
            m.values().for_each(|c| vocabulary(c, props, enums));
        }
        Value::Array(a) => a.iter().for_each(|c| vocabulary(c, props, enums)),
        _ => {}
    }
}

fn missing(items: impl IntoIterator<Item = String>, hay: &str) -> Vec<String> {
    items.into_iter().filter(|i| !word_in(hay, i)).collect()
}

#[test]
fn every_diagnostic_code_has_a_reference_entry() {
    let r = reference();
    let m: Vec<_> = code::ALL
        .iter()
        .map(|(c, _)| (*c).to_string())
        .filter(|c| !r.contains(&format!("`{c}`")))
        .collect();
    assert!(m.is_empty(), "codes without a reference entry: {m:?}");
}

#[test]
fn every_raised_diagnostic_code_has_an_executed_example_on_the_errors_page() {
    let page =
        std::fs::read_to_string(root().join("website/src/content/docs/format/reference/errors.md"))
            .unwrap();
    let missing: Vec<&str> = code::ALL
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| {
            let d = code::describe(c).unwrap_or("");
            let reserved = d.contains("Reserved for") || d.contains("arrive in a later");
            !reserved && !page.contains(&format!("### Example: `{c}`"))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "codes without an example section: {missing:?}; run `cargo xtask docs`"
    );
}

#[test]
fn every_schema_property_and_value_is_referenced() {
    let r = reference();
    let (mut props, mut enums) = (BTreeSet::new(), BTreeSet::new());
    for f in ["diagram.schema.json", "theme.schema.json"] {
        vocabulary(&schema(f), &mut props, &mut enums);
    }
    let m = missing(props.into_iter().chain(enums), &r);
    assert!(m.is_empty(), "undocumented: {m:?}");
}

#[test]
fn every_schema_property_and_value_has_an_example() {
    let e = examples();
    let (mut props, mut enums) = (BTreeSet::new(), BTreeSet::new());
    for f in ["diagram.schema.json", "theme.schema.json"] {
        vocabulary(&schema(f), &mut props, &mut enums);
    }
    let m = missing(props.into_iter().chain(enums), &e);
    assert!(m.is_empty(), "no example uses: {m:?}");
}

#[test]
fn anchors_markers_routes_and_jumps_are_documented_and_exemplified() {
    let (r, e) = (reference(), examples());
    let names: Vec<String> = Anchor::ALL
        .iter()
        .map(|a| a.as_str().to_string())
        .chain(Marker::ALL.iter().map(|m| m.as_str().to_string()))
        .chain(RouteStyle::ALL.iter().map(|m| m.as_str().to_string()))
        .chain(Side::ALL.iter().map(|m| m.as_str().to_string()))
        .chain(Jumps::ALL.iter().map(|m| m.as_str().to_string()))
        .collect();
    assert!(
        missing(names.clone(), &r).is_empty(),
        "undocumented: {:?}",
        missing(names.clone(), &r)
    );
    assert!(
        missing(names.clone(), &e).is_empty(),
        "no example: {:?}",
        missing(names, &e)
    );
}

#[test]
fn style_properties_are_documented_and_exemplified() {
    let (r, e) = (reference(), examples());
    let names: Vec<String> = style::property_names()
        .into_iter()
        .map(String::from)
        .collect();
    assert!(
        missing(names.clone(), &r).is_empty(),
        "undocumented: {:?}",
        missing(names.clone(), &r)
    );
    assert!(
        missing(names.clone(), &e).is_empty(),
        "no example: {:?}",
        missing(names, &e)
    );
}

#[test]
fn builtin_theme_tokens_are_documented_and_exemplified() {
    let (r, e) = (reference(), examples());
    let mut names = BTreeSet::new();
    for (reference_name, _) in theme::BUILTIN {
        let doc = format!("boxscape: \"0.1\"\ntitle: x\ntheme:\n  - {reference_name}\n");
        let l = boxscape_core::load(
            doc.as_bytes(),
            &Default::default(),
            &boxscape_core::resolver::InMemoryResolver::new(),
        );
        names.extend(l.themes.tokens.keys().cloned());
    }
    let docs: Vec<_> = names
        .iter()
        .filter(|n| !r.contains(&format!("`${n}`")))
        .collect();
    assert!(
        docs.is_empty(),
        "tokens without a reference entry: {docs:?}"
    );
    let ex: Vec<_> = names
        .iter()
        .filter(|n| !e.contains(&format!("${n}")))
        .collect();
    assert!(ex.is_empty(), "tokens no example uses: {ex:?}");
}

/// INV-Q5 (feature 003): every built-in theme has a reference entry and an executed example, the
/// retirement diagnostic is documented, and `corners` is documented.
#[test]
fn builtin_themes_and_feature_003_additions_are_documented_and_exemplified() {
    let (r, e) = (reference(), examples());
    for (name, _) in theme::BUILTIN {
        assert!(r.contains(name), "{name} has no reference entry");
        if *name != "boxscape/default@1" {
            assert!(e.contains(name), "no example uses {name}");
        }
    }
    for retired in theme::RETIRED {
        assert!(r.contains(retired.0), "retired {} undocumented", retired.0);
    }
    for (name, _) in theme::BUILTIN {
        let doc = format!("boxscape: \"0.1\"\ntitle: x\ntheme:\n  - {name}\n");
        let l = boxscape_core::load(
            doc.as_bytes(),
            &Default::default(),
            &boxscape_core::resolver::InMemoryResolver::new(),
        );
        let t = l
            .themes
            .themes
            .iter()
            .find(|t| t.reference == *name)
            .unwrap();
        for rule in &t.doc.rules {
            assert!(
                r.contains(&format!("| `{}` |", rule.select)),
                "{name}: rule {} undocumented",
                rule.select
            );
        }
        for (kind, slots) in &t.doc.containers {
            for slot in slots.keys() {
                assert!(
                    r.contains(&format!("| `{kind}` | `{slot}` |")),
                    "{name}: slot {kind}.{slot} undocumented"
                );
            }
        }
    }
    assert!(r.contains("ref.retired_theme"));
    assert!(r.contains("route.radius"));
    let geometry = std::fs::read_to_string(
        root().join("website/src/content/docs/format/reference/geometry.md"),
    )
    .unwrap();
    assert!(geometry.contains("corners"));
}

#[test]
fn the_generated_reference_is_up_to_date() {
    // `cargo xtask docs` output is committed; this fails when the committed pages lag the code.
    let r = reference();
    assert!(r.contains("Generated by `cargo xtask docs`"));
    for (c, _) in code::ALL {
        if let Some(d) = code::describe(c) {
            assert!(
                r.contains(d),
                "{c}: description not in the committed pages; run `cargo xtask docs`"
            );
        }
    }
}

/// INV-Q4/INV-Q5 for feature 002: the geometry reference names every rounding point, constant and
/// marker, and every geometry fixture (executed by `geom_conformance.rs`) appears in a guide page.
#[test]
fn geometry_reference_and_fixtures_are_documented() {
    use boxscape_core::geom::num;
    let page = std::fs::read_to_string(
        root().join("website/src/content/docs/format/reference/geometry.md"),
    )
    .unwrap_or_else(|e| panic!("geometry.md: {e}; run `cargo xtask docs`"));
    for p in num::ROUNDING_POINTS {
        assert!(page.contains(p.id), "rounding point {} undocumented", p.id);
    }
    for name in [
        "RANGE_LIMIT",
        "INV_SQRT2",
        "LINE_HEIGHT_DEFAULT",
        "ROUTE_STUB_DEFAULT",
        "JUMP_SIZE_DEFAULT",
        "CANVAS_MARGIN_DEFAULT",
        "CYLINDER_CAP_DIV",
        "ALIGNED_TOLERANCE",
    ] {
        assert!(page.contains(name), "constant {name} undocumented");
    }
    for m in Marker::ALL {
        assert!(
            page.contains(&format!("`{}`", m.as_str())),
            "marker {} missing from geometry.md",
            m.as_str()
        );
    }
    for code in [
        "resolve.overflow",
        "route.marker_clearance",
        "route.overlap",
    ] {
        assert!(page.contains(code), "{code} missing from geometry.md");
    }
    let guides = std::fs::read_dir(root().join("website/src/content/docs/format"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "mdx"))
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect::<String>();
    for e in std::fs::read_dir(root().join("examples/geometry")).unwrap() {
        let name = e.unwrap().file_name().to_string_lossy().to_string();
        if name.ends_with(".boxscape.yaml") {
            assert!(
                guides.contains(&format!("examples/geometry/{name}"))
                    || guides.contains(&format!("geometry/{name}"))
                    || guides.contains(&format!(
                        "<Example name=\"geometry/{}\"",
                        name.trim_end_matches(".boxscape.yaml")
                    )),
                "{name} is not shown in any guide page"
            );
        }
    }
}

/// INV-Q4/INV-Q5 (feature 002): every property that changes resolved geometry is used in the code of
/// at least one executed geometry fixture (comments do not count) and named in a guide page.
#[test]
fn every_geometry_property_has_an_executed_fixture_and_a_guide_mention() {
    let mut fixtures = String::new();
    for e in std::fs::read_dir(root().join("examples/geometry")).unwrap() {
        let p = e.unwrap().path();
        if p.to_string_lossy().ends_with(".boxscape.yaml") {
            for l in std::fs::read_to_string(p).unwrap().lines() {
                if !l.trim_start().starts_with('#') {
                    fixtures.push_str(l);
                    fixtures.push('\n');
                }
            }
        }
    }
    let mut guides = String::new();
    for e in std::fs::read_dir(root().join("website/src/content/docs/format")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "mdx") {
            guides.push_str(&std::fs::read_to_string(p).unwrap());
        }
    }
    // (fixture spelling, guide spelling)
    let required: &[(&str, &str)] = &[
        ("font.family", "font.family"),
        ("font.size", "font.size"),
        ("font.weight", "font.weight"),
        ("line.height", "line.height"),
        ("text.align", "text.align"),
        ("max-width", "max-width"),
        ("marker.size", "marker.size"),
        ("jump.size", "jump.size"),
        ("jump.shape", "jump.shape"),
        ("route.stub", "route.stub"),
        ("route.radius", "route.radius"),
        ("route.radius:", "corners"),
        ("via:", "route.via"),
        ("segments:", "route.segments"),
        ("exit:", "route.exit"),
        ("enter:", "route.enter"),
        ("style: curve", "curve"),
        ("style: straight", "straight"),
        ("jumps:", "jumps"),
        ("mode: stack", "stack"),
        ("mode: flow", "flow"),
        ("mode: grid", "grid"),
        ("gap:", "gap"),
        ("justify:", "justify"),
        ("align:", "align"),
        ("direction:", "direction"),
        ("columns:", "columns"),
        ("padding:", "padding"),
        ("anchor: [", "anchor"),
        ("min-size", "min-size"),
        ("max-size", "max-size"),
        ("order:", "order"),
        ("clip:", "clip"),
        ("kind:", "slots"),
        ("slots:", "slots"),
        ("canvas:", "canvas"),
        ("offset:", "offset"),
        ("labels:", "labels"),
        ("ends:", "marker"),
    ];
    for (in_fixture, in_guide) in required {
        assert!(
            fixtures.contains(in_fixture),
            "no geometry fixture uses `{in_fixture}`"
        );
        assert!(
            guides.contains(in_guide),
            "no guide page mentions `{in_guide}`"
        );
    }
}

/// FR-024 (feature 005): the default box size tokens and the `origin` of resolved geometry are in the
/// generated reference and exercised by an executed example or fixture.
#[test]
fn default_box_size_tokens_and_origin_are_documented_and_exemplified() {
    let reference = reference();
    let defaults = boxscape_core::load(
        b"boxscape: \"0.1\"\ntitle: x\n",
        &Default::default(),
        &boxscape_core::resolver::InMemoryResolver::new(),
    );
    for token in ["size.box.width", "size.box.height"] {
        assert!(
            defaults.themes.tokens.contains_key(token),
            "the default theme lacks `{token}`"
        );
        assert!(
            reference.contains(&format!("`${token}`")) || reference.contains(&format!("`{token}`")),
            "token `{token}` has no reference entry"
        );
        assert!(
            examples().contains(token),
            "no example sets or uses `{token}`"
        );
    }
    assert!(
        reference.contains("`origin`"),
        "the geometry reference does not document `origin`"
    );
    let mut origins = 0;
    for e in std::fs::read_dir(root().join("examples/geometry")).unwrap() {
        let p = e.unwrap().path();
        if p.to_string_lossy().ends_with(".geometry.json")
            && std::fs::read_to_string(p).unwrap().contains("\"origin\"")
        {
            origins += 1;
        }
    }
    assert!(origins > 0, "no executed fixture shows an `origin`");
}

#[test]
fn badges_text_zones_and_their_parts_are_documented_and_exemplified() {
    use boxscape_core::model::Position;
    let reference = reference();
    let examples = examples();
    let guide = std::fs::read_to_string(
        root().join("website/src/content/docs/format/badges-and-text-zones.mdx"),
    )
    .unwrap();
    // Every position is used as a key by an example and named in the guide.
    for p in Position::ALL {
        let key = format!("{}:", p.as_str());
        assert!(
            examples.lines().any(|l| l.trim_start().starts_with(&key)),
            "no example uses the position `{}`",
            p.as_str()
        );
        assert!(
            guide.contains(p.as_str()),
            "the guide omits `{}`",
            p.as_str()
        );
    }
    // New style property, token, parts, classes and codes.
    for name in ["text.gap", "radius.pill", "muted", "small"] {
        assert!(
            guide.contains(name) || reference.contains(name),
            "no docs for `{name}`"
        );
        assert!(examples.contains(name), "no example uses `{name}`");
    }
    for part in ["box::badge", "box::zone"] {
        assert!(guide.contains(part), "the guide omits `{part}`");
    }
    for c in [
        "schema.unsupported_position",
        "schema.unsupported_property",
        "layout.badge_overlap",
    ] {
        assert!(reference.contains(c), "the error reference omits `{c}`");
        assert!(
            root()
                .join(format!("examples/errors/{c}.invalid.yaml"))
                .exists(),
            "no error example for `{c}`"
        );
    }
    // Both geometry fields are documented in the geometry reference.
    assert!(reference.contains("`texts`") && reference.contains("`badges`"));
}

//! Table and entity consistency (`erd.*`).

use std::collections::BTreeMap;

use crate::diag::{Diagnostic, code};
use crate::model::element::Body;
use crate::model::id::Id;

use super::Cx;

fn report(cx: &mut Cx<'_>, c: &str, message: String, hint: String, path: &str) {
    cx.diags.push(
        Diagnostic::coded(c, message)
            .with_hint(hint)
            .at(cx.spans.location(path, true)),
    );
}

fn suggest<'a>(
    cx: &mut Cx<'_>,
    names: impl Iterator<Item = &'a str> + Clone,
    wrong: &str,
    what: &str,
) -> String {
    cx.nearest(names.clone(), wrong).map_or_else(
        || format!("Known {what}: {}.", names.collect::<Vec<_>>().join(", ")),
        |n| format!("Did you mean '{n}'?"),
    )
}

fn duplicate_columns<'a>(cx: &mut Cx<'_>, ids: impl Iterator<Item = &'a Id>, path: &str) {
    let mut seen: BTreeMap<String, &Id> = BTreeMap::new();
    for id in ids {
        if let Some(first) = seen.insert(id.as_str().to_ascii_lowercase(), id) {
            report(
                cx,
                code::ERD_DUPLICATE_COLUMN,
                format!("Columns '{first}' and '{id}' differ only by case."),
                "Rename one of the columns.".to_string(),
                &format!("{path}.columns.{id}"),
            );
        }
    }
}

/// Checks column names, row cells, row styles and references.
pub fn check(cx: &mut Cx<'_>) {
    let found = cx.diagram.walk_elements();
    let entities: BTreeMap<&str, Vec<&str>> = found
        .iter()
        .filter_map(|f| match (&f.element.body, f.id) {
            (Body::Entity(e), Some(id)) => {
                Some((id.as_str(), e.columns.keys().map(Id::as_str).collect()))
            }
            _ => None,
        })
        .collect();
    for f in &found {
        if cx.spend(1) {
            return;
        }
        match &f.element.body {
            Body::Table(t) => {
                duplicate_columns(cx, t.columns.keys(), &f.path);
                for (row, cells) in &t.rows {
                    for column in cells.keys().filter(|c| !t.columns.contains_key(*c)) {
                        let hint = suggest(
                            cx,
                            t.columns.keys().map(Id::as_str),
                            column.as_str(),
                            "columns",
                        );
                        report(
                            cx,
                            code::ERD_UNKNOWN_COLUMN,
                            format!("Row '{row}' names a column '{column}' that does not exist."),
                            hint,
                            &format!("{}.rows.{row}.{column}", f.path),
                        );
                    }
                }
                for row in t.row_styles.keys().filter(|r| !t.rows.contains_key(*r)) {
                    let hint = suggest(cx, t.rows.keys().map(Id::as_str), row.as_str(), "rows");
                    report(
                        cx,
                        code::REF_UNKNOWN_ROW,
                        format!("'row-styles' names a row '{row}' that does not exist."),
                        hint,
                        &format!("{}.row-styles.{row}", f.path),
                    );
                }
            }
            Body::Entity(e) => {
                duplicate_columns(cx, e.columns.keys(), &f.path);
                for (name, a) in &e.columns {
                    let Some(target) = &a.references else {
                        continue;
                    };
                    let known = target.split_once('.').is_some_and(|(entity, column)| {
                        entities.get(entity).is_some_and(|c| c.contains(&column))
                    });
                    if !known {
                        let all: Vec<String> = entities
                            .iter()
                            .flat_map(|(e, c)| c.iter().map(move |c| format!("{e}.{c}")))
                            .collect();
                        let hint = suggest(cx, all.iter().map(String::as_str), target, "columns");
                        report(
                            cx,
                            code::ERD_UNKNOWN_COLUMN,
                            format!("'{name}' references '{target}', which does not exist."),
                            hint,
                            &format!("{}.columns.{name}.references", f.path),
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

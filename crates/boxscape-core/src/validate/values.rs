//! Static checks on value forms: references, cycles, chain depth, tokens (FR-011c). Resolving
//! values to numbers is feature 002.

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, code, nearest};
use crate::model::element::{Edges, Element, Found};
use crate::model::id::Id;
use crate::value::{Amount, Length, Value};

use super::Cx;

/// A value found on an element, with the property path it came from.
struct Site<'a> {
    path: String,
    value: &'a Value,
}

fn pair_sites<'a>(
    f: &Found<'a>,
    name: &str,
    pair: Option<&'a [Value; 2]>,
    out: &mut Vec<Site<'a>>,
) {
    if let Some(p) = pair {
        for (i, v) in p.iter().enumerate() {
            out.push(Site {
                path: format!("{}.{name}.{i}", f.path),
                value: v,
            });
        }
    }
}

fn length_tokens<'a>(path: &str, l: &'a Length, out: &mut Vec<(String, &'a str)>) {
    if let Length::Token(t) = l {
        out.push((path.to_string(), t));
    }
}

fn edge_tokens<'a>(path: &str, e: Option<&'a Edges>, out: &mut Vec<(String, &'a str)>) {
    match e {
        Some(Edges::All(l)) => length_tokens(path, l, out),
        Some(Edges::Each(four)) => {
            for (i, l) in four.iter().enumerate() {
                length_tokens(&format!("{path}.{i}"), l, out);
            }
        }
        None => {}
    }
}

fn element_tokens<'a>(f: &Found<'a>, el: &'a Element, out: &mut Vec<(String, &'a str)>) {
    edge_tokens(&format!("{}.margin", f.path), el.margin.as_ref(), out);
    if let Some(w) = &el.max_width {
        length_tokens(&format!("{}.max-width", f.path), w, out);
    }
    if let Some(c) = el.container() {
        edge_tokens(&format!("{}.padding", f.path), c.padding.as_ref(), out);
        if let Some(Some(g)) = c.layout.as_ref().map(|l| l.gap.as_ref()) {
            length_tokens(&format!("{}.layout.gap", f.path), g, out);
        }
    }
}

fn value_token(v: &Value) -> Option<&str> {
    match v {
        Value::Relative {
            offset: Some(o), ..
        } => match &o.amount {
            Amount::Token(t) => Some(t),
            Amount::Fixed(_) => None,
        },
        Value::Token(t)
        | Value::EndRelative {
            amount: Amount::Token(t),
            ..
        } => Some(t),
        _ => None,
    }
}

/// Runs every static value check.
pub fn check(cx: &mut Cx<'_>) {
    let found = cx.diagram.walk_elements();
    let by_id: BTreeMap<&Id, &Found<'_>> = found
        .iter()
        .filter_map(|f| f.id.map(|id| (id, f)))
        .collect();
    let mut edges: BTreeMap<&Id, BTreeMap<&Id, String>> = BTreeMap::new();
    for f in &found {
        if cx.spend(1) {
            return;
        }
        let el = f.element;
        let mut sites = Vec::new();
        pair_sites(f, "at", el.at.as_ref(), &mut sites);
        pair_sites(f, "size", el.size.as_ref(), &mut sites);
        pair_sites(f, "min-size", el.min_size.as_ref(), &mut sites);
        pair_sites(f, "max-size", el.max_size.as_ref(), &mut sites);
        let mut tokens: Vec<(String, &str)> = Vec::new();
        element_tokens(f, el, &mut tokens);
        for s in &sites {
            if let Some(t) = value_token(s.value) {
                tokens.push((s.path.clone(), t));
            }
            if let Value::Relative { target, .. } = s.value {
                check_target(cx, &by_id, target, &s.path);
                if let Some((tid, _)) = by_id.get_key_value(&target.id) {
                    if let Some(me) = f.id {
                        edges
                            .entry(me)
                            .or_default()
                            .entry(tid)
                            .or_insert_with(|| s.path.clone());
                    }
                }
            }
        }
        for (path, name) in tokens {
            if cx.tokens.contains_key(name) {
                continue;
            }
            let hint = nearest(cx.tokens.keys().map(String::as_str), name).map_or_else(
                || "Define the token under 'tokens:', or use one from the theme.".to_string(),
                |n| format!("Did you mean '${n}'?"),
            );
            let d = Diagnostic::coded(code::REF_UNKNOWN_TOKEN, format!("Unknown token '${name}'."))
                .with_hint(hint)
                .at(cx.spans.location(&path, false));
            cx.diags.push(d);
        }
    }
    connector_values(cx, &by_id);
    cycles_and_depth(cx, &edges);
}

fn connector_values(cx: &mut Cx<'_>, by_id: &BTreeMap<&Id, &Found<'_>>) {
    for (cid, c) in &cx.diagram.connectors {
        let Some(r) = &c.route else { continue };
        let mut sites: Vec<(String, &Value)> = Vec::new();
        for (i, p) in r.via.iter().enumerate() {
            for (axis, v) in p.iter().enumerate() {
                sites.push((format!("connectors.{cid}.route.via.{i}.{axis}"), v));
            }
        }
        for (i, v) in &r.segments {
            sites.push((format!("connectors.{cid}.route.segments.{i}"), v));
        }
        for (path, v) in sites {
            if let Value::Relative { target, .. } = v {
                check_target(cx, by_id, target, &path);
            }
            if let Some(name) = value_token(v) {
                if !cx.tokens.contains_key(name) {
                    let d = Diagnostic::coded(
                        code::REF_UNKNOWN_TOKEN,
                        format!("Unknown token '${name}'."),
                    )
                    .with_hint("Define the token under 'tokens:', or use one from the theme.")
                    .at(cx.spans.location(&path, false));
                    cx.diags.push(d);
                }
            }
        }
    }
}

fn check_target(
    cx: &mut Cx<'_>,
    by_id: &BTreeMap<&Id, &Found<'_>>,
    target: &crate::value::Ref,
    path: &str,
) {
    let Some(found) = by_id.get(&target.id) else {
        if cx.skipped.contains(&target.id) {
            return;
        }
        let hint = nearest(by_id.keys().map(|i| i.as_str()), target.id.as_str()).map_or_else(
            || "Check that the element is defined.".to_string(),
            |n| format!("Did you mean '{n}'?"),
        );
        let d = Diagnostic::coded(
            code::REF_UNKNOWN_ELEMENT,
            format!("Unknown element '{}'.", target.id),
        )
        .with_hint(hint)
        .at(cx.spans.location(path, false));
        cx.diags.push(d);
        return;
    };
    if target.parts.len() < 2 {
        return;
    }
    let slot = target.parts.first().map_or("", String::as_str);
    let slots: &[&str] = found.element.container().map_or(&[], |c| c.kind.slots());
    if slots.contains(&slot) {
        return;
    }
    let hint = nearest(slots.iter().copied(), slot).map_or_else(
        || {
            if slots.is_empty() {
                format!(
                    "'{}' has no slots; write {}.<anchor> instead.",
                    target.id, target.id
                )
            } else {
                format!("'{}' has the slots: {}.", target.id, slots.join(", "))
            }
        },
        |n| format!("Did you mean '{n}'?"),
    );
    let d = Diagnostic::coded(
        code::REF_UNKNOWN_SLOT,
        format!("'{}' has no slot '{slot}'.", target.id),
    )
    .with_hint(hint)
    .at(cx.spans.location(path, false));
    cx.diags.push(d);
}

fn cycles_and_depth(cx: &mut Cx<'_>, edges: &BTreeMap<&Id, BTreeMap<&Id, String>>) {
    // Strongly connected components by iterative Tarjan over a sorted node list.
    let nodes: Vec<&Id> = edges
        .iter()
        .flat_map(|(k, v)| std::iter::once(*k).chain(v.keys().copied()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index_of: BTreeMap<&Id, usize> = nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let adj: Vec<Vec<usize>> = nodes
        .iter()
        .map(|n| {
            edges
                .get(n)
                .map(|m| m.keys().filter_map(|t| index_of.get(t).copied()).collect())
                .unwrap_or_default()
        })
        .collect();
    let comps = tarjan(&adj);
    let mut in_cycle = BTreeSet::new();
    let mut reports = Vec::new();
    for comp in comps {
        let self_loop = comp.len() == 1
            && comp
                .first()
                .is_some_and(|n| adj.get(*n).is_some_and(|a| a.contains(n)));
        if comp.len() < 2 && !self_loop {
            continue;
        }
        in_cycle.extend(comp.iter().copied());
        let mut members: Vec<usize> = comp.clone();
        members.sort_unstable();
        // Walk from the smallest member along the smallest in-component edge until it closes.
        let start = members.first().copied().unwrap_or(0);
        let mut chain = vec![start];
        let mut cur = start;
        while let Some(next) = adj
            .get(cur)
            .and_then(|a| a.iter().copied().filter(|n| members.contains(n)).min())
        {
            chain.push(next);
            if next == start || chain.len() > members.len() + 1 {
                break;
            }
            cur = next;
        }
        reports.push((chain, members));
    }
    reports.sort();
    report_cycles(cx, edges, &nodes, reports);
    report_depth(cx, edges, &nodes, &adj, &in_cycle);
}

type CycleReport = (Vec<usize>, Vec<usize>);

fn report_cycles(
    cx: &mut Cx<'_>,
    edges: &BTreeMap<&Id, BTreeMap<&Id, String>>,
    nodes: &[&Id],
    reports: Vec<CycleReport>,
) {
    for (chain, members) in reports {
        let names: Vec<&str> = chain
            .iter()
            .filter_map(|i| nodes.get(*i))
            .map(|i| i.as_str())
            .collect();
        let mut related = Vec::new();
        let mut first_path = None;
        for m in &members {
            let Some(me) = nodes.get(*m) else { continue };
            if let Some(path) = edges
                .get(me)
                .and_then(|t| {
                    t.iter()
                        .find(|(k, _)| members.iter().any(|x| nodes.get(*x) == Some(*k)))
                })
                .map(|(_, p)| p)
            {
                if first_path.is_none() {
                    first_path = Some(path.clone());
                }
                related.push(cx.spans.location(path, false));
            }
        }
        let mut d = Diagnostic::coded(
            code::VALUE_CYCLE,
            format!(
                "Values depend on each other in a loop: {}.",
                names.join(" -> ")
            ),
        )
        .with_hint("Make one of these values fixed, or reference something outside the loop.");
        if let Some(p) = &first_path {
            d = d.at(cx.spans.location(p, false));
        }
        d.related = related
            .into_iter()
            .skip(usize::from(first_path.is_some()))
            .collect();
        cx.diags.push(d);
    }
}

fn report_depth(
    cx: &mut Cx<'_>,
    edges: &BTreeMap<&Id, BTreeMap<&Id, String>>,
    nodes: &[&Id],
    adj: &[Vec<usize>],
    in_cycle: &BTreeSet<usize>,
) {
    // Longest dependency chain outside cycles.
    let mut depth: Vec<Option<usize>> = vec![None; nodes.len()];
    let mut worst: Option<(usize, usize)> = None;
    for start in 0..nodes.len() {
        if in_cycle.contains(&start) {
            continue;
        }
        let d = chain_depth(start, adj, in_cycle, &mut depth);
        if worst.is_none_or(|(w, _)| d > w) {
            worst = Some((d, start));
        }
    }
    if let Some((d, start)) = worst {
        if let Some(diag) = cx.limits.check_ref_depth(d) {
            let at = nodes
                .get(start)
                .and_then(|n| edges.get(n))
                .and_then(|m| m.values().next())
                .map(|p| cx.spans.location(p, false));
            cx.diags.push(match at {
                Some(l) => diag.at(l),
                None => diag,
            });
        }
    }
}

fn chain_depth(
    n: usize,
    adj: &[Vec<usize>],
    skip: &BTreeSet<usize>,
    memo: &mut [Option<usize>],
) -> usize {
    if let Some(Some(d)) = memo.get(n) {
        return *d;
    }
    let below = adj.get(n).map_or(0, |a| {
        a.iter()
            .filter(|t| !skip.contains(t))
            .map(|t| chain_depth(*t, adj, skip, memo))
            .max()
            .unwrap_or(0)
    });
    let d = below + 1;
    if let Some(slot) = memo.get_mut(n) {
        *slot = Some(d);
    }
    d
}

fn tarjan(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    struct St<'a> {
        adj: &'a [Vec<usize>],
        index: Vec<Option<usize>>,
        low: Vec<usize>,
        on: Vec<bool>,
        stack: Vec<usize>,
        next: usize,
        out: Vec<Vec<usize>>,
    }
    fn go(s: &mut St<'_>, v: usize) {
        if let Some(i) = s.index.get_mut(v) {
            *i = Some(s.next);
        }
        if let Some(l) = s.low.get_mut(v) {
            *l = s.next;
        }
        s.next += 1;
        s.stack.push(v);
        if let Some(o) = s.on.get_mut(v) {
            *o = true;
        }
        let succ: Vec<usize> = s.adj.get(v).cloned().unwrap_or_default();
        for w in succ {
            if s.index.get(w).copied().flatten().is_none() {
                go(s, w);
                let lw = s.low.get(w).copied().unwrap_or(0);
                if let Some(l) = s.low.get_mut(v) {
                    *l = (*l).min(lw);
                }
            } else if s.on.get(w).copied().unwrap_or(false) {
                let iw = s.index.get(w).copied().flatten().unwrap_or(0);
                if let Some(l) = s.low.get_mut(v) {
                    *l = (*l).min(iw);
                }
            }
        }
        if s.low.get(v).copied() == s.index.get(v).copied().flatten() {
            let mut comp = Vec::new();
            while let Some(w) = s.stack.pop() {
                if let Some(o) = s.on.get_mut(w) {
                    *o = false;
                }
                comp.push(w);
                if w == v {
                    break;
                }
            }
            s.out.push(comp);
        }
    }
    let n = adj.len();
    let mut s = St {
        adj,
        index: vec![None; n],
        low: vec![0; n],
        on: vec![false; n],
        stack: Vec::new(),
        next: 0,
        out: Vec::new(),
    };
    for v in 0..n {
        if s.index.get(v).copied().flatten().is_none() {
            go(&mut s, v);
        }
    }
    s.out
}

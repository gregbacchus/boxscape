//! Old (non en-US) spellings and the hint that names the replacement (feature 005, FR-029).

use crate::diag::Diagnostic;

/// Old spelling and its en-US replacement: lower case, whole words, every form listed explicitly.
/// The spelling guard test reads this table too, so a word added here is enforced everywhere.
pub const OLD_SPELLINGS: &[(&str, &str)] = &[
    ("centre", "center"),
    ("centres", "centers"),
    ("centred", "centered"),
    ("centring", "centering"),
    ("topcentre", "topcenter"),
    ("bottomcentre", "bottomcenter"),
    ("colour", "color"),
    ("colours", "colors"),
    ("coloured", "colored"),
    ("colouring", "coloring"),
    ("recolour", "recolor"),
    ("recolours", "recolors"),
    ("grey", "gray"),
    ("greys", "grays"),
    ("behaviour", "behavior"),
    ("behaviours", "behaviors"),
    ("neighbour", "neighbor"),
    ("neighbours", "neighbors"),
    ("neighbouring", "neighboring"),
    ("catalogue", "catalog"),
    ("catalogues", "catalogs"),
    ("catalogued", "cataloged"),
    ("colourise", "colorize"),
    ("canonicalises", "canonicalizes"),
    ("licence", "license"),
    ("licences", "licenses"),
    ("normalise", "normalize"),
    ("normalised", "normalized"),
    ("normalises", "normalizes"),
    ("normalising", "normalizing"),
    ("normalisation", "normalization"),
    ("serialise", "serialize"),
    ("serialised", "serialized"),
    ("serialises", "serializes"),
    ("serialising", "serializing"),
    ("serialisation", "serialization"),
    ("deserialise", "deserialize"),
    ("deserialised", "deserialized"),
    ("deserialising", "deserializing"),
    ("canonicalise", "canonicalize"),
    ("canonicalised", "canonicalized"),
    ("canonicalising", "canonicalizing"),
    ("canonicalisation", "canonicalization"),
    ("finalise", "finalize"),
    ("finalised", "finalized"),
    ("finalises", "finalizes"),
    ("finalising", "finalizing"),
    ("initialise", "initialize"),
    ("initialised", "initialized"),
    ("recognise", "recognize"),
    ("organise", "organize"),
    ("optimise", "optimize"),
    ("summarise", "summarize"),
    ("customise", "customize"),
    ("visualise", "visualize"),
    ("virtualise", "virtualize"),
    ("tokenise", "tokenize"),
    ("tokenised", "tokenized"),
    ("tokenises", "tokenizes"),
    ("tokenising", "tokenizing"),
    ("randomised", "randomized"),
    ("memoisation", "memoization"),
    ("memoised", "memoized"),
    ("specialised", "specialized"),
    ("sanitised", "sanitized"),
    ("honour", "honor"),
    ("honoured", "honored"),
    ("honours", "honors"),
    ("honouring", "honoring"),
    ("favour", "favor"),
    ("favours", "favors"),
    ("travelling", "traveling"),
    ("labelled", "labeled"),
    ("labelling", "labeling"),
    ("modelled", "modeled"),
    ("modelling", "modeling"),
];

/// The en-US replacement for `word` (lower case), when it is an old spelling.
#[must_use]
pub fn replacement(word: &str) -> Option<&'static str> {
    OLD_SPELLINGS
        .iter()
        .find(|(old, _)| *old == word)
        .map(|(_, new)| *new)
}

/// `text` with every old spelling that forms a whole word (or a whole `.`/`-` separated segment) replaced
/// by its en-US form, keeping the case of an initial capital; `None` when nothing changed.
#[must_use]
pub fn corrected(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, changed: &mut bool| {
        if word.is_empty() {
            return;
        }
        let lower = word.to_ascii_lowercase();
        if let Some(new) = replacement(&lower) {
            *changed = true;
            if word.chars().next().is_some_and(char::is_uppercase) {
                let mut cs = new.chars();
                if let Some(f) = cs.next() {
                    out.push(f.to_ascii_uppercase());
                    out.push_str(cs.as_str());
                }
            } else {
                out.push_str(new);
            }
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out, &mut changed);
            out.push(c);
        }
    }
    flush(&mut word, &mut out, &mut changed);
    changed.then_some(out)
}

/// Adds an en-US hint to every diagnostic whose message names an old spelling: the first
/// space-separated chunk of the message that contains one, corrected.
pub fn annotate(diagnostics: &mut [Diagnostic]) {
    for d in diagnostics {
        let chunk = d
            .message
            .split(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | '`' | ',' | '(' | ')'))
            .map(|c| c.trim_start_matches('$').trim_end_matches(['.', ':', ';']))
            .find(|c| corrected(c).is_some());
        let Some(chunk) = chunk else { continue };
        let Some(fixed) = corrected(chunk) else {
            continue;
        };
        let lead = format!("Spelling is en-US: use '{fixed}'.");
        d.hint = Some(match d.hint.take() {
            Some(h) if !h.is_empty() => format!("{lead} {h}"),
            _ => lead,
        });
    }
}

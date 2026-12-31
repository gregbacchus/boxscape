//! Sequence diagrams (feature 011): names, activations, lifetimes and replies.

use std::collections::{BTreeMap, BTreeSet};

use super::Cx;
use crate::diag::{Diagnostic, code, nearest};
use crate::model::element::Body;
use crate::model::id::Id;
use crate::model::sequence::{Message, MessageKind, NotePlace, Sequence, Step};

/// Unknown names that get a "did you mean": each search reads every name.
const SUGGESTIONS: usize = 20;

/// What has happened so far.
#[derive(Clone, Default)]
struct State<'a> {
    active: BTreeMap<&'a Id, usize>,
    created: BTreeSet<&'a Id>,
    destroyed: BTreeSet<&'a Id>,
    calls: BTreeSet<(&'a Id, &'a Id)>,
}

struct Walk<'a, 'c, 'd> {
    cx: &'c mut Cx<'d>,
    seq: &'a Sequence,
    /// Participants that some message creates.
    born: BTreeSet<&'a Id>,
    path: String,
    /// Suggestions still to make.
    suggestions: usize,
}

impl<'a> Walk<'a, '_, '_> {
    fn report(&mut self, code: &'static str, path: &str, message: String, hint: &str) {
        let at = self.cx.spans.location(path, false);
        self.cx
            .diags
            .push(Diagnostic::coded(code, message).with_hint(hint).at(at));
    }

    fn known(&mut self, id: &Id, path: &str) -> bool {
        if self.seq.participants.contains_key(id) {
            return true;
        }
        let names = self.seq.participants.keys().map(Id::as_str);
        let near = (self.suggestions > 0)
            .then(|| nearest(names, id.as_str()))
            .flatten();
        self.suggestions = self.suggestions.saturating_sub(1);
        let hint = near.map_or_else(
            || "Declare it under participants.".to_string(),
            |n| format!("Did you mean '{n}'?"),
        );
        self.report(
            code::REF_UNKNOWN_PARTICIPANT,
            path,
            format!("There is no participant '{id}'."),
            &hint,
        );
        false
    }

    fn steps(&mut self, steps: &'a [Step], path: &str, state: &mut State<'a>) {
        for (i, step) in steps.iter().enumerate() {
            if self.cx.spend(1) {
                return;
            }
            let path = format!("{path}.{i}");
            match step {
                Step::Message(m) => self.message(m, &path, state),
                Step::Fragment(f) => {
                    // Each branch starts from a copy of what is known.
                    let size = state.calls.len() + state.created.len() + state.active.len();
                    let copies = f.branches.len() + 1;
                    if self
                        .cx
                        .spend(u64::try_from(size * copies).unwrap_or(u64::MAX))
                    {
                        return;
                    }
                    let before = state.clone();
                    self.steps(&f.steps, &format!("{path}.steps"), state);
                    for (b, branch) in f.branches.iter().enumerate() {
                        let mut other = before.clone();
                        self.steps(&branch.steps, &format!("{path}.else.{b}.steps"), &mut other);
                        // What any branch creates has a head from there on.
                        state.created.extend(other.created);
                    }
                }
                Step::Note(n) => match &n.place {
                    NotePlace::Over(ids) => {
                        for id in ids {
                            self.known(id, &format!("{path}.over"));
                        }
                    }
                    NotePlace::LeftOf(id) => {
                        self.known(id, &format!("{path}.left-of"));
                    }
                    NotePlace::RightOf(id) => {
                        self.known(id, &format!("{path}.right-of"));
                    }
                },
                Step::Ref(r) => {
                    for id in &r.over {
                        self.known(id, &format!("{path}.over"));
                    }
                }
                Step::Divider { .. } | Step::Delay { .. } => {}
            }
        }
    }

    fn message(&mut self, m: &'a Message, path: &str, state: &mut State<'a>) {
        let from = m
            .from
            .as_ref()
            .filter(|id| self.known(id, &format!("{path}.from")));
        let to =
            m.to.as_ref()
                .filter(|id| self.known(id, &format!("{path}.to")));
        if m.create {
            match to {
                Some(id)
                    if from != to && state.created.insert(id) && !state.destroyed.contains(id) => {}
                _ => self.report(
                    code::SEQUENCE_LIFETIME,
                    &format!("{path}.create"),
                    "'create' needs a receiver that does not exist yet.".to_string(),
                    "Create a participant once, before any other message to it.",
                ),
            }
        }
        for (id, end) in [(from, "from"), (to, "to")] {
            let Some(id) = id else { continue };
            let unborn = self.born.contains(id) && !state.created.contains(id);
            if unborn || state.destroyed.contains(id) {
                let when = if unborn {
                    "not yet created"
                } else {
                    "destroyed"
                };
                self.report(
                    code::SEQUENCE_LIFETIME,
                    &format!("{path}.{end}"),
                    format!("'{id}' is {when} here."),
                    "Move the message between the participant's create and destroy.",
                );
            }
        }
        match (m.kind, from, to) {
            (MessageKind::Sync, Some(a), Some(b)) => {
                state.calls.insert((a, b));
            }
            (MessageKind::Reply, Some(a), Some(b)) if !state.calls.remove(&(b, a)) => {
                self.report(
                    code::SEQUENCE_REPLY_WITHOUT_CALL,
                    path,
                    format!("'{b}' has no unanswered call to '{a}'."),
                    "Use type: async for a message that answers nothing.",
                );
            }
            _ => {}
        }
        if m.deactivate {
            let count = from.and_then(|id| state.active.get_mut(id));
            match count {
                Some(n) if *n > 0 => *n -= 1,
                _ => self.report(
                    code::SEQUENCE_NOT_ACTIVE,
                    &format!("{path}.deactivate"),
                    "The sender has no activation to end.".to_string(),
                    "Put activate: true on the message that starts it.",
                ),
            }
        }
        if let Some(id) = to {
            if m.activate {
                *state.active.entry(id).or_default() += 1;
            }
            if m.destroy {
                state.destroyed.insert(id);
            }
        }
    }
}

fn created<'a>(steps: &'a [Step], out: &mut BTreeSet<&'a Id>) {
    for step in steps {
        match step {
            Step::Message(m) if m.create => out.extend(m.to.as_ref()),
            Step::Fragment(f) => {
                created(&f.steps, out);
                for b in &f.branches {
                    created(&b.steps, out);
                }
            }
            _ => {}
        }
    }
}

/// Every `sequence` element.
pub fn check(cx: &mut Cx<'_>) {
    let diagram = cx.diagram;
    for f in diagram.walk_elements() {
        let Body::Sequence(seq) = &f.element.body else {
            continue;
        };
        let mut born = BTreeSet::new();
        created(&seq.steps, &mut born);
        let mut walk = Walk {
            cx,
            seq,
            born,
            path: f.path.clone(),
            suggestions: SUGGESTIONS,
        };
        let path = format!("{}.steps", walk.path);
        walk.steps(&seq.steps, &path, &mut State::default());
        for (gid, group) in &seq.groups {
            let path = format!("{}.groups.{gid}.participants", walk.path);
            let mut places: Vec<usize> = group
                .participants
                .iter()
                .filter(|id| walk.known(id, &path))
                .filter_map(|id| seq.participants.get_index_of(id))
                .collect();
            places.sort_unstable();
            if places
                .windows(2)
                .any(|w| matches!(w, [a, b] if *b != *a + 1))
            {
                walk.report(
                    code::VALUE_BAD_FORM,
                    &path,
                    "The participants of a group must be next to each other.".to_string(),
                    "Reorder participants, or split the group.",
                );
            }
        }
    }
}

//! Canonical form of the `sequence` element (feature 011).

use super::entry;
use crate::model::id::Id;
use crate::model::sequence::{
    Message, MessageKind, NotePlace, Participant, ParticipantKind, Sequence, Step,
};
use crate::yaml::{Entry, Node};

fn name<T: Copy + PartialEq>(table: &[(&'static str, T)], value: T) -> &'static str {
    table
        .iter()
        .find(|(_, v)| *v == value)
        .map_or("", |(n, _)| n)
}

fn class(m: &mut Vec<Entry>, class: &[String]) {
    if !class.is_empty() {
        let mut names = class.to_vec();
        names.sort();
        names.dedup();
        m.push(entry(
            "class",
            Node::seq(names.into_iter().map(Node::string).collect()),
        ));
    }
}

fn flag(m: &mut Vec<Entry>, key: &str, on: bool) {
    if on {
        m.push(entry(key, Node::raw("true")));
    }
}

fn text(m: &mut Vec<Entry>, key: &str, value: &str) {
    if !value.is_empty() {
        m.push(entry(key, Node::string(value.to_string())));
    }
}

/// One id as a scalar, several as a list.
fn ids(ids: &[Id]) -> Node {
    match ids {
        [one] => Node::string(one.to_string()),
        many => Node::seq(many.iter().map(|i| Node::string(i.to_string())).collect()),
    }
}

fn participant(p: &Participant) -> Node {
    if p.kind == ParticipantKind::Service && p.icon.is_none() && p.class.is_empty() {
        return Node::string(p.text.clone());
    }
    let mut m = Vec::new();
    text(&mut m, "text", &p.text);
    if p.kind != ParticipantKind::Service {
        m.push(entry(
            "kind",
            Node::raw(name(&ParticipantKind::ALL, p.kind)),
        ));
    }
    if let Some(icon) = &p.icon {
        m.push(entry("icon", Node::string(icon.clone())));
    }
    class(&mut m, &p.class);
    Node::map(m)
}

fn message(msg: &Message) -> Node {
    let mut m = Vec::new();
    for (key, id) in [("from", &msg.from), ("to", &msg.to)] {
        if let Some(id) = id {
            m.push(entry(key, Node::string(id.to_string())));
        }
    }
    text(&mut m, "text", &msg.text);
    if msg.kind != MessageKind::Sync {
        m.push(entry("type", Node::raw(name(&MessageKind::ALL, msg.kind))));
    }
    flag(&mut m, "activate", msg.activate);
    flag(&mut m, "deactivate", msg.deactivate);
    flag(&mut m, "create", msg.create);
    flag(&mut m, "destroy", msg.destroy);
    class(&mut m, &msg.class);
    Node::map(m)
}

fn steps(list: &[Step]) -> Node {
    Node::seq(list.iter().map(step).collect())
}

fn step(s: &Step) -> Node {
    let mut m = Vec::new();
    match s {
        Step::Message(msg) => return message(msg),
        Step::Fragment(f) => {
            m.push(entry("fragment", Node::raw(f.fragment.as_str())));
            text(&mut m, "text", &f.text);
            m.push(entry("steps", steps(&f.steps)));
            if !f.branches.is_empty() {
                let branches = f.branches.iter().map(|b| {
                    let mut m = Vec::new();
                    text(&mut m, "text", &b.text);
                    m.push(entry("steps", steps(&b.steps)));
                    Node::map(m)
                });
                m.push(entry("else", Node::seq(branches.collect())));
            }
            class(&mut m, &f.class);
        }
        Step::Note(n) => {
            m.push(entry("note", Node::string(n.note.clone())));
            m.push(match &n.place {
                NotePlace::Over(over) => entry("over", ids(over)),
                NotePlace::LeftOf(id) => entry("left-of", Node::string(id.to_string())),
                NotePlace::RightOf(id) => entry("right-of", Node::string(id.to_string())),
            });
            class(&mut m, &n.class);
        }
        Step::Ref(r) => {
            m.push(entry("ref", Node::string(r.name.clone())));
            m.push(entry("over", ids(&r.over)));
            class(&mut m, &r.class);
        }
        Step::Divider { divider } => m.push(entry("divider", Node::string(divider.clone()))),
        Step::Delay { delay } => m.push(entry("delay", Node::string(delay.clone()))),
    }
    Node::map(m)
}

pub(super) fn entries(m: &mut Vec<Entry>, s: &Sequence) {
    flag(m, "autonumber", s.autonumber);
    let people = s
        .participants
        .iter()
        .map(|(id, p)| entry(id.as_str(), participant(p)));
    m.push(entry("participants", Node::map(people.collect())));
    if !s.groups.is_empty() {
        let groups = s.groups.iter().map(|(id, g)| {
            let mut m = Vec::new();
            text(&mut m, "text", &g.text);
            let members = g.participants.iter().map(|i| Node::string(i.to_string()));
            m.push(entry("participants", Node::seq(members.collect())));
            entry(id.as_str(), Node::map(m))
        });
        m.push(entry("groups", Node::map(groups.collect())));
    }
    m.push(entry("steps", steps(&s.steps)));
}

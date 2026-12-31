//! The `sequence` element: participants and ordered steps (feature 011).

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::Serialize;

use crate::model::id::Id;

/// An interaction between participants, over time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Sequence {
    /// Number the messages.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub autonumber: bool,
    /// Who takes part, by id, left to right.
    #[schemars(with = "std::collections::BTreeMap<String, Participant>")]
    pub participants: IndexMap<Id, Participant>,
    /// Named bands behind adjacent participants.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    #[schemars(with = "std::collections::BTreeMap<String, ParticipantGroup>")]
    pub groups: IndexMap<Id, ParticipantGroup>,
    /// What happens, in order.
    pub steps: Vec<Step>,
}

/// The look of a participant's head.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ParticipantKind {
    /// A rectangle.
    #[default]
    Service,
    /// A person, with no outline.
    Actor,
    /// A cylinder.
    Database,
    /// A lying cylinder.
    Queue,
    /// A dashed rectangle, for a system that is not yours.
    Boundary,
}

impl ParticipantKind {
    /// Every kind, by name.
    pub const ALL: [(&'static str, Self); 5] = [
        ("service", Self::Service),
        ("actor", Self::Actor),
        ("database", Self::Database),
        ("queue", Self::Queue),
        ("boundary", Self::Boundary),
    ];
}

/// One participant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Participant {
    /// The name shown.
    pub text: String,
    /// The look.
    #[serde(skip_serializing_if = "is_service")]
    pub kind: ParticipantKind,
    /// A `library:name` icon above the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Style classes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_service(k: &ParticipantKind) -> bool {
    *k == ParticipantKind::Service
}

/// A named band behind adjacent participants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ParticipantGroup {
    /// The band's title.
    pub text: String,
    /// Its participants, which must be next to each other.
    #[schemars(with = "Vec<String>")]
    pub participants: Vec<Id>,
}

/// What a message is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MessageKind {
    /// A call: a solid line with a filled head.
    #[default]
    Sync,
    /// A one-way send: a solid line with an open head.
    Async,
    /// An answer: a dashed line with an open head.
    Reply,
    /// An answer that arrives in parts: a dashed line with two open heads.
    Stream,
}

impl MessageKind {
    /// Every kind, by name.
    pub const ALL: [(&'static str, Self); 4] = [
        ("sync", Self::Sync),
        ("async", Self::Async),
        ("reply", Self::Reply),
        ("stream", Self::Stream),
    ];
}

/// A message between participants, or to or from outside the diagram.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
// Each flag is its own key in the format.
#[allow(clippy::struct_excessive_bools)]
pub struct Message {
    /// The sender; absent for a found message.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub from: Option<Id>,
    /// The receiver; absent for a lost message.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub to: Option<Id>,
    /// The label.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// What the message is.
    #[serde(rename = "type", skip_serializing_if = "is_sync")]
    pub kind: MessageKind,
    /// The receiver starts an activation.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub activate: bool,
    /// The sender ends its latest activation.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deactivate: bool,
    /// The receiver begins to exist here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub create: bool,
    /// The receiver ceases to exist here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub destroy: bool,
    /// Style classes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_sync(k: &MessageKind) -> bool {
    *k == MessageKind::Sync
}

/// The operator of a fragment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FragmentKind {
    /// Alternatives.
    Alt,
    /// Optional.
    Opt,
    /// Repeated.
    Loop,
    /// In parallel.
    Par,
    /// Not to be interrupted.
    Critical,
    /// Leaves the enclosing interaction.
    Break,
    /// A plain labeled group.
    Group,
}

impl FragmentKind {
    /// Every operator, by name.
    pub const ALL: [(&'static str, Self); 7] = [
        ("alt", Self::Alt),
        ("opt", Self::Opt),
        ("loop", Self::Loop),
        ("par", Self::Par),
        ("critical", Self::Critical),
        ("break", Self::Break),
        ("group", Self::Group),
    ];

    /// The name in the format.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, k)| *k == self)
            .map_or("group", |(n, _)| n)
    }

    /// Whether `else` branches are allowed.
    #[must_use]
    pub const fn has_branches(self) -> bool {
        matches!(self, Self::Alt | Self::Par | Self::Critical)
    }
}

/// A further branch of a fragment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Branch {
    /// The guard.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// What happens in it.
    pub steps: Vec<Step>,
}

/// A frame around steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Fragment {
    /// The operator.
    pub fragment: FragmentKind,
    /// The guard or title.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// What happens in it.
    pub steps: Vec<Step>,
    /// Further branches.
    #[serde(rename = "else", skip_serializing_if = "Vec::is_empty")]
    pub branches: Vec<Branch>,
    /// Style classes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
}

/// Where a note sits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum NotePlace {
    /// Over one participant, or spanning from the first to the last listed.
    Over(#[schemars(with = "Vec<String>")] Vec<Id>),
    /// Left of a participant.
    LeftOf(#[schemars(with = "String")] Id),
    /// Right of a participant.
    RightOf(#[schemars(with = "String")] Id),
}

/// A note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Note {
    /// The words.
    pub note: String,
    /// Where.
    #[serde(flatten)]
    pub place: NotePlace,
    /// Style classes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
}

/// A reference to another interaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Reference {
    /// Its name.
    #[serde(rename = "ref")]
    pub name: String,
    /// The participants it covers.
    #[schemars(with = "Vec<String>")]
    pub over: Vec<Id>,
    /// Style classes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
}

/// One thing that happens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Step {
    /// A frame around steps.
    Fragment(Fragment),
    /// A note.
    Note(Note),
    /// A reference to another interaction.
    Ref(Reference),
    /// A section heading across the diagram.
    Divider {
        /// The heading.
        divider: String,
    },
    /// Time passing.
    Delay {
        /// How it reads.
        delay: String,
    },
    /// A message.
    Message(Message),
}

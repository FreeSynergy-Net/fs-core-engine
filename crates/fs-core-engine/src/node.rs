//! The node: one drawn block with its already bound and displayed values. No record, no action and no reference to a record is
//! in a node; a secret arrives only as `Masked`.
//!
//! Pattern: Composite (a tree of nodes) with a typed value enum per slot.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::geometry::Geometry;
use crate::names::{BlockName, DisplayText, PictureName, SlotName};

/// The id of a node of the CLIENT tree. Opaque. Ids from [`TRUSTED_RANGE_START`] on belong to the trusted layer; a client node with
/// such an id is refused by `Scene::check`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(u64);

/// The first id of the trusted range. Client ids are below it.
pub const TRUSTED_RANGE_START: u64 = 1 << 63;

impl NodeId {
    /// An id from a number (unchecked here, `Scene::check` refuses the trusted range).
    #[must_use]
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number.
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }

    /// Whether the id lies in the trusted range.
    #[must_use]
    pub fn in_trusted_range(self) -> bool {
        self.0 >= TRUSTED_RANGE_START
    }
}

/// The id of a node of the TRUSTED layer: a separate type, so a client [`Node`] (which carries a [`NodeId`]) can never carry one.
/// Only the four fixed ids below exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrustedNodeId(u64);

impl TrustedNodeId {
    /// The frame with the program identity.
    pub const FRAME: Self = Self(TRUSTED_RANGE_START);
    /// The AI mark.
    pub const AI_MARK: Self = Self(TRUSTED_RANGE_START + 1);
    /// The safe zone.
    pub const SAFE_ZONE: Self = Self(TRUSTED_RANGE_START + 2);
    /// The vault and door prompt.
    pub const PROMPT: Self = Self(TRUSTED_RANGE_START + 3);

    /// The number (always in the trusted range).
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }
}

/// One state flag of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateFlag {
    /// The node has the keyboard focus (of its own window).
    Focused,
    /// The node does not react.
    Disabled,
    /// The node is selected.
    Selected,
    /// The node waits for something.
    Busy,
    /// The pointer is over the node.
    Hovered,
    /// The node is pressed.
    Pressed,
}

/// The set of state flags of a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeState(u8);

impl NodeState {
    const fn bit(flag: StateFlag) -> u8 {
        1 << flag as u8
    }

    /// The state with `flag` set.
    #[must_use]
    pub fn with(self, flag: StateFlag) -> Self {
        Self(self.0 | Self::bit(flag))
    }

    /// Whether `flag` is set.
    #[must_use]
    pub fn has(self, flag: StateFlag) -> bool {
        self.0 & Self::bit(flag) != 0
    }
}

/// The value of one slot: already bound and displayed. There is no record id and no reference in it. Non-exhaustive: a reader that does not
/// know a kind (a later one) treats the slot as not drawn.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotValue {
    /// A displayed text.
    Text(DisplayText),
    /// A displayed whole number.
    Number(i64),
    /// A yes or no.
    Flag(bool),
    /// A picture by name; the engine resolves it.
    Picture(PictureName),
    /// A list of nodes (rows, items).
    List(Vec<Node>),
    /// A secret: shown as dots, carries no content and no length.
    Masked,
    /// The parts of the block of the node, for the outline mode (an engine without it draws nothing of it).
    Parts(Vec<crate::parts::PartOutline>),
}

/// A named slot of a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// The slot name.
    pub name: SlotName,
    /// The displayed value.
    pub value: SlotValue,
}

/// One drawn block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// The id of the node (client range).
    pub id: NodeId,
    /// The block that draws it.
    pub block: BlockName,
    /// The displayed values.
    pub slots: Vec<Slot>,
    /// The state flags.
    pub state: NodeState,
    /// The children.
    pub children: Vec<Node>,
    /// Where it sits.
    pub geometry: Geometry,
}

impl Node {
    /// A node without slots, state or children.
    #[must_use]
    pub fn new(id: NodeId, block: BlockName, geometry: Geometry) -> Self {
        Self {
            id,
            block,
            slots: Vec::new(),
            state: NodeState::default(),
            children: Vec::new(),
            geometry,
        }
    }

    /// The node with one more slot.
    #[must_use]
    pub fn with_slot(mut self, name: SlotName, value: SlotValue) -> Self {
        self.slots.push(Slot { name, value });
        self
    }

    /// The node with one more child.
    #[must_use]
    pub fn with_child(mut self, child: Node) -> Self {
        self.children.push(child);
        self
    }

    /// The node with a state.
    #[must_use]
    pub fn with_state(mut self, state: NodeState) -> Self {
        self.state = state;
        self
    }

    /// The value of the slot called `name`, when the node has one.
    #[must_use]
    pub fn slot(&self, name: &str) -> Option<&SlotValue> {
        self.slots
            .iter()
            .find(|s| s.name.as_str() == name)
            .map(|s| &s.value)
    }

    /// The displayed text of the slot `name`; a secret reads as `None` (an engine draws its own dots, never a length).
    #[must_use]
    pub fn text_slot(&self, name: &str) -> Option<&str> {
        match self.slot(name) {
            Some(SlotValue::Text(text)) => Some(text.as_str()),
            _ => None,
        }
    }

    /// The whole number of the slot `name`.
    #[must_use]
    pub fn number_slot(&self, name: &str) -> Option<i64> {
        match self.slot(name) {
            Some(SlotValue::Number(n)) => Some(*n),
            _ => None,
        }
    }

    /// The yes or no of the slot `name`; a missing slot is no.
    #[must_use]
    pub fn flag_slot(&self, name: &str) -> bool {
        matches!(self.slot(name), Some(SlotValue::Flag(true)))
    }

    /// The picture NAME of the slot `name` (a text of the same name is no picture).
    #[must_use]
    pub fn picture_slot(&self, name: &str) -> Option<&str> {
        match self.slot(name) {
            Some(SlotValue::Picture(picture)) => Some(picture.as_str()),
            _ => None,
        }
    }

    /// The items of the list slot `name`; a missing slot is an empty list.
    #[must_use]
    pub fn list_slot(&self, name: &str) -> &[Node] {
        match self.slot(name) {
            Some(SlotValue::List(items)) => items,
            _ => &[],
        }
    }

    /// Is the slot `name` a secret?
    #[must_use]
    pub fn is_masked(&self, name: &str) -> bool {
        matches!(self.slot(name), Some(SlotValue::Masked))
    }

    /// All nodes of this tree in drawing order: a node, then the nodes of its slot lists, then its children.
    pub(crate) fn preorder<'a>(&'a self, out: &mut Vec<&'a Node>) {
        out.push(self);
        for slot in &self.slots {
            if let SlotValue::List(items) = &slot.value {
                for item in items {
                    item.preorder(out);
                }
            }
        }
        for child in &self.children {
            child.preorder(out);
        }
    }
}

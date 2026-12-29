//! The typed names of the scene: block, slot, look, icon and picture names, and the bounded displayed text. Each is parsed once at the
//! edge; no bare string travels in the scene.
//!
//! Pattern: Value object (parse, don't validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SceneCode, SceneRefusal, refuse};

/// The longest name in bytes.
pub const NAME_MAX: usize = 64;

/// The longest displayed text in bytes.
pub const TEXT_MAX: usize = 4096;

fn parse_kebab(text: &str, what: &str) -> Result<String, SceneRefusal> {
    let chars_ok = text
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if text.is_empty()
        || text.len() > NAME_MAX
        || !chars_ok
        || text.starts_with('-')
        || text.ends_with('-')
        || text.contains("--")
    {
        return Err(refuse(SceneCode::NameBad).with_text("what", what));
    }
    Ok(text.to_owned())
}

macro_rules! kebab_name {
    ($(#[$doc:meta])* $name:ident, $what:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Parses a name: lower-case ASCII letters, digits and single `-`, not empty, at most [`NAME_MAX`] bytes.
            ///
            /// # Errors
            /// `name-bad` (with `what`) when the text is not such a name.
            pub fn parse(text: &str) -> Result<Self, SceneRefusal> {
                parse_kebab(text, $what).map(Self)
            }

            /// The name as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

kebab_name!(
    /// The name of a block (a drawn component kind such as `button`). It is a name only: this crate does not depend on any component crate.
    BlockName,
    "block"
);
kebab_name!(
    /// The name of a slot of a node (such as `label`).
    SlotName,
    "slot"
);
kebab_name!(
    /// The name of a look (theme and style layers) the scene is drawn with.
    LookName,
    "look"
);
kebab_name!(
    /// The name of an icon.
    IconName,
    "icon"
);
kebab_name!(
    /// The name of a picture a node shows; the engine resolves it, the scene holds no bytes.
    PictureName,
    "picture"
);
kebab_name!(
    /// The name of a key in a key gesture (`enter`, `ctrl-s`, `arrow-left`). The contract only guarantees a kebab name; the ONE owner of the
    /// key spelling (the order of the modifiers, the key word) is `is_spelled` with `MODIFIER_ORDER` of `fs-core-door-keys`, which this
    /// contract does not restate. Typed text is NOT a key: it travels as `TextInput`, so a plain `s` in a text field is text and `ctrl-s` is a key.
    KeyName,
    "key"
);

/// A text that is already displayed (bound and worded), bounded by [`TEXT_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DisplayText(String);

impl DisplayText {
    /// Wraps a displayed text.
    ///
    /// # Errors
    /// `text-too-long` (with `length`, `ceiling`) when the text is longer than [`TEXT_MAX`] bytes.
    pub fn new(text: &str) -> Result<Self, SceneRefusal> {
        if text.len() > TEXT_MAX {
            return Err(refuse(SceneCode::TextTooLong)
                .with_number("length", text.len() as u64)
                .with_number("ceiling", TEXT_MAX as u64));
        }
        Ok(Self(text.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The block name of the status line of a program window (slot `text` the line, slot `problem` a flag). One spelling for the compositor
/// that composes the block and the engine that draws it; the contract keeps no closed list of block names and checks none of these.
pub const STATUS_LINE: &str = "status-line";

/// The block name of the menu bar of a program window (its children are the menu entries).
pub const MENU_BAR: &str = "menu-bar";

/// The block name of one menu entry (slots `label`, `icon`, `shortcut`, `reason`, `mark`; the flags `Disabled` and `Selected` are state flags).
pub const MENU_ENTRY: &str = "menu-entry";

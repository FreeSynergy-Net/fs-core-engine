//! `fs-core-engine`: the ONE draw contract of the display engines (the compositor is its caller). A window is one [`Scene`]: a look, a tree of [`Node`]s whose slots
//! hold values that are already bound and displayed, and a [`TrustedLayer`] only the compositor fills. The engine draws it
//! ([`EngineDraw`]) and hands back gestures ([`SceneEvent`]).
//!
//! What is NOT here, by design: no record id, no reference, no action, no window handle, no component crate, no wire. A secret is
//! only [`SlotValue::Masked`]. A gesture carries only its own data. The trusted layer is plain data, drawn last, and accepted only on a connection whose audience is `Compositor` (`Scene::check_for`, which every engine calls first);
//! a client node in the trusted id range, or a trusted block name in the client tree, is refused by `Scene::check`.
//!
//! Input is routed by the one function `route_input`: while a prompt is open, keys and text stay grabbed by the prompt, but a positioned
//! press outside the prompt (and outside the other trusted regions) still reaches the client.
//!
//! Pattern: Port (a trait with data-only types) around a Composite scene.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod clip;
mod cursor;
mod draw;
mod edit;
mod edit_host;
mod event;
mod geometry;
mod names;
mod node;
mod parts;
mod path;
mod profile;
mod refusal;
mod route;
mod scene;
mod scene_tokens;
mod shapes;
mod shared;
mod token_value;
mod tokens;
mod trusted;
mod window;
mod window_size;

pub use clip::{CLIP_TEXT_MAX_BYTES, ClipText};
pub use cursor::Cursor;
pub use draw::{
    DrawStep, DrawTarget, EngineCapabilities, EngineDraw, Frame, FrameFormat, MaxSize, draw_order,
};
pub use edit::{
    ByteRange, EditRefusal, Edited, INSERT_MAX_BYTES, MAX_BYTES_SLOT, Revision, Selected, SetText,
    TEXT_MAX_BYTES_CEILING, TextChange, max_bytes_of,
};
pub use edit_host::{EditQueue, HostText};
pub use event::{Gesture, Point, SceneEvent, TrustedEvent};
pub use geometry::{EXTENT_CODE_CEILING, Geometry, POSITION_CODE_CEILING};
pub use names::{
    BlockName, DisplayText, IconName, KeyName, LookName, MENU_BAR, MENU_ENTRY, NAME_MAX,
    PictureName, STATUS_LINE, SlotName, TEXT_MAX,
};
pub use node::{
    Node, NodeId, NodeState, Slot, SlotValue, StateFlag, TRUSTED_RANGE_START, TrustedNodeId,
};
pub use parts::{PARTS_PER_NODE_MAX, PARTS_PER_SCENE_MAX, PartOutline, parts_of};
pub use path::{PATH_COMMANDS_MAX, PathCommand, parse_path};
pub use profile::{Capability, EngineProfile, Shown};
pub use refusal::{EngineFailure, SceneCode, SceneRefusal, engine_failed, refuse};
pub use route::{RawInput, Routed, cursor_at, route_input};
pub use scene::{
    CheckedScene, DEPTH_CODE_CEILING, NODES_CODE_CEILING, Scene, SceneBounds, TRUSTED_BLOCK_PREFIX,
    WIDTH_CODE_CEILING,
};
pub use scene_tokens::{SceneToken, SceneTokenSet};
pub use shapes::{
    CANVAS, PAN_MAX_PX, PICTURE_VIEW, PictureFit, SHAPE, ShapeKind, ZOOM_MAX_PERCENT,
    ZOOM_MIN_PERCENT, pan_px, zoom_percent,
};
pub use token_value::{NUMBER_MAX, PostEffect, TokenValue};
pub use tokens::{LENGTH_MAX_PX, Token, TokenKind, TokenSet};
pub use trusted::{AiMark, ConnectionAudience, FrameFace, PromptFace, PromptKind, TrustedLayer};
pub use window::{Presenting, WINDOW_SIDE_MAX, WINDOW_SIDE_MIN, WindowHost, WindowSpec};
pub use window_size::{CELLS_SIDE_MAX, CELLS_SIDE_MIN, Extent, ResizeLatest, SizeUnit, Taken};

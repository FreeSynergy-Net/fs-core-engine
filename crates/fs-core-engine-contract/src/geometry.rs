//! Where a node sits: position and size in logical pixels (the unit of the scene; the engine scales it to device pixels).
//!
//! Pattern: Value object with a checked constructor (bounds under code ceilings).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SceneCode, SceneRefusal, refuse};

/// The largest absolute position value in logical pixels.
pub const POSITION_CODE_CEILING: i32 = 65_536;

/// The largest width or height in logical pixels.
pub const EXTENT_CODE_CEILING: u32 = 16_384;

/// Position and size of a node, in logical pixels, relative to its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Geometry {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

impl Geometry {
    /// A geometry from values.
    ///
    /// # Errors
    /// `geometry-bad` (with `field`, `value`, `ceiling`) when a position value is beyond [`POSITION_CODE_CEILING`] or a size above [`EXTENT_CODE_CEILING`].
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Result<Self, SceneRefusal> {
        for (field, value) in [("x", x), ("y", y)] {
            if value.unsigned_abs() > POSITION_CODE_CEILING.unsigned_abs() {
                return Err(bad(
                    field,
                    u64::from(value.unsigned_abs()),
                    POSITION_CODE_CEILING.unsigned_abs(),
                ));
            }
        }
        for (field, value) in [("width", width), ("height", height)] {
            if value > EXTENT_CODE_CEILING {
                return Err(bad(field, u64::from(value), EXTENT_CODE_CEILING));
            }
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }

    /// The left edge.
    #[must_use]
    pub fn x(self) -> i32 {
        self.x
    }

    /// The top edge.
    #[must_use]
    pub fn y(self) -> i32 {
        self.y
    }

    /// The width.
    #[must_use]
    pub fn width(self) -> u32 {
        self.width
    }

    /// The height.
    #[must_use]
    pub fn height(self) -> u32 {
        self.height
    }
}

fn bad(field: &str, value: u64, ceiling: u32) -> SceneRefusal {
    refuse(SceneCode::GeometryBad)
        .with_text("field", field)
        .with_number("value", value)
        .with_number("ceiling", u64::from(ceiling))
}

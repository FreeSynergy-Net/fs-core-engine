//! The size of a window after a resize, as the host port hands it to the engine: an extent that carries its UNIT as a type, clamped into the
//! bounds of that unit, and the one place where a drag of hundreds of size changes becomes ONE layout per frame.
//!
//! Pattern: Value object (the extent) + Latest-wins buffer (the coalescer); the unit of an engine is declared once, a mismatch is refused.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::window::{WINDOW_SIDE_MAX, WINDOW_SIDE_MIN};

/// The smallest side of a terminal window, in cells.
pub const CELLS_SIDE_MIN: u32 = 1;
/// The largest side of a terminal window, in cells.
pub const CELLS_SIDE_MAX: u32 = 1_024;

/// The unit of a size: what one number means. An engine declares ONE; a size of another unit is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeUnit {
    /// Character cells (a terminal engine).
    Cells,
    /// Logical pixels, before the scale factor of the screen (a window engine). A change of the scale factor is a separate callback, later.
    LogicalPixels,
}

impl SizeUnit {
    /// The smallest side in this unit.
    #[must_use]
    pub const fn min(self) -> u32 {
        match self {
            Self::Cells => CELLS_SIDE_MIN,
            Self::LogicalPixels => WINDOW_SIDE_MIN,
        }
    }

    /// The largest side in this unit.
    #[must_use]
    pub const fn max(self) -> u32 {
        match self {
            Self::Cells => CELLS_SIDE_MAX,
            Self::LogicalPixels => WINDOW_SIDE_MAX,
        }
    }
}

/// A window size in one unit. Made only by [`Extent::new`], which clamps each side into the bounds of the unit (a window manager may send
/// any number; a clamp is never a refusal and never a crash).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    unit: SizeUnit,
    width: u32,
    height: u32,
    clamped: bool,
}

impl Extent {
    /// The extent of `width` by `height` in `unit`, each side clamped into `unit.min()..=unit.max()`.
    #[must_use]
    pub fn new(unit: SizeUnit, width: u32, height: u32) -> Self {
        let side = |value: u32| value.clamp(unit.min(), unit.max());
        let (clamped_width, clamped_height) = (side(width), side(height));
        Self {
            unit,
            width: clamped_width,
            height: clamped_height,
            clamped: clamped_width != width || clamped_height != height,
        }
    }

    /// The unit of both sides.
    #[must_use]
    pub const fn unit(&self) -> SizeUnit {
        self.unit
    }

    /// The width, inside the bounds of the unit.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The height, inside the bounds of the unit.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// True when a side was moved into the bounds.
    #[must_use]
    pub const fn was_clamped(&self) -> bool {
        self.clamped
    }
}

/// What [`ResizeLatest::take`] hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The latest extent.
    pub extent: Extent,
    /// True only the FIRST time an extent that had to be clamped is taken: the engine logs the clamp once, not once per frame.
    pub first_clamp: bool,
}

/// Keeps only the LATEST size: a drag gives hundreds of size changes, the engine lays out once per frame.
#[derive(Debug)]
pub struct ResizeLatest {
    unit: SizeUnit,
    latest: Option<Extent>,
    clamp_seen: bool,
}

impl ResizeLatest {
    /// A buffer for an engine whose one unit is `unit`.
    #[must_use]
    pub const fn new(unit: SizeUnit) -> Self {
        Self {
            unit,
            latest: None,
            clamp_seen: false,
        }
    }

    /// Notes `extent` and drops the one before it.
    ///
    /// # Errors
    /// `geometry-bad` when `extent` is in another unit than the engine's; the size is not kept.
    pub fn push(&mut self, extent: Extent) -> Result<(), SceneRefusal> {
        if extent.unit() != self.unit {
            return Err(refuse(SceneCode::GeometryBad));
        }
        self.latest = Some(extent);
        Ok(())
    }

    /// The latest size since the last call, once; nothing when no size came.
    pub fn take(&mut self) -> Option<Taken> {
        let extent = self.latest.take()?;
        let first_clamp = extent.was_clamped() && !self.clamp_seen;
        self.clamp_seen |= extent.was_clamped();
        Some(Taken {
            extent,
            first_clamp,
        })
    }
}

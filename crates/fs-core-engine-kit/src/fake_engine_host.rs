//! A fake engine host for tests: it stands in for the real host extension (`fs-core-host-engine`) until that exists. It builds the
//! audience of a connection from a stamp, binds every connection to the draw targets it opened, and answers a foreign target with
//! nothing (events) or `target-not-yours` (draw).
//!
//! The stamp here, [`FakeStamp`], is a TEST DOUBLE of the verified stamp of the door client. It is never a real stamp type and proves
//! nothing; the real host takes the audience from the verified stamp of `fs-core-connector`.
//!
//! Pattern: Fake (a scripted host around a real or fake `EngineDraw`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

use fs_core_engine_contract::{
    ConnectionAudience, DrawTarget, EngineDraw, Frame, Scene, SceneCode, SceneEvent, SceneRefusal,
    TrustedEvent, refuse,
};

/// A TEST DOUBLE of the verified stamp of the door client: it only says whether the subject is the compositor. It is not a real stamp.
#[derive(Clone, Copy, Debug)]
pub struct FakeStamp {
    subject_is_compositor: bool,
}

impl FakeStamp {
    /// The stamp of the compositor.
    #[must_use]
    pub fn compositor() -> Self {
        Self {
            subject_is_compositor: true,
        }
    }

    /// The stamp of any client.
    #[must_use]
    pub fn client() -> Self {
        Self {
            subject_is_compositor: false,
        }
    }
}

/// One connection to the fake host: its audience and the targets it opened. Only the host builds one.
#[derive(Debug)]
pub struct HostConnection {
    audience: ConnectionAudience,
    targets: HashSet<DrawTarget>,
}

impl HostConnection {
    /// The audience the host derived from the stamp.
    #[must_use]
    pub fn audience(&self) -> ConnectionAudience {
        self.audience
    }

    fn owns(&self, target: DrawTarget) -> bool {
        self.targets.contains(&target)
    }
}

/// The fake engine host around an engine `E`.
#[derive(Debug)]
pub struct FakeEngineHost<E: EngineDraw> {
    engine: E,
    next_target: AtomicU64,
}

impl<E: EngineDraw> FakeEngineHost<E> {
    /// A host around `engine`.
    #[must_use]
    pub fn new(engine: E) -> Self {
        Self {
            engine,
            next_target: AtomicU64::new(1),
        }
    }

    /// The engine behind the host (a test feeds its inputs here).
    #[must_use]
    pub fn engine(&self) -> &E {
        &self.engine
    }

    /// Makes a connection. The ONLY place that builds an audience: `Compositor` for the stamp of the compositor, `Other` for every
    /// other stamp.
    #[must_use]
    pub fn connect(&self, stamp: FakeStamp) -> HostConnection {
        let audience = if stamp.subject_is_compositor {
            ConnectionAudience::Compositor
        } else {
            ConnectionAudience::Other
        };
        HostConnection {
            audience,
            targets: HashSet::new(),
        }
    }

    /// Opens a new draw target and binds it to `connection`.
    pub fn open_target(&self, connection: &mut HostConnection) -> DrawTarget {
        let target = DrawTarget(self.next_target.fetch_add(1, Ordering::Relaxed));
        connection.targets.insert(target);
        target
    }

    /// Draws a scene on a target of the connection: `check_for` with the audience of the connection, then the engine.
    ///
    /// # Errors
    /// `target-not-yours` for a target the connection did not open, every refusal of `Scene::check_for`, and what the engine answers.
    pub fn draw(
        &self,
        connection: &HostConnection,
        target: DrawTarget,
        scene: &Scene,
    ) -> Result<Frame, SceneRefusal> {
        if !connection.owns(target) {
            return Err(refuse(SceneCode::TargetNotYours));
        }
        self.engine
            .draw(target, scene.check_for(connection.audience)?)
    }

    /// The client events of a target of the connection; a foreign target answers an empty list.
    #[must_use]
    pub fn deliver_client(
        &self,
        connection: &HostConnection,
        target: DrawTarget,
    ) -> Vec<SceneEvent> {
        if connection.owns(target) {
            self.engine.deliver_client(target)
        } else {
            Vec::new()
        }
    }

    /// The trusted events of a target of the connection: the audience refusal comes first, then a foreign target answers an empty list.
    ///
    /// # Errors
    /// `trusted-events-need-compositor-audience` for a connection that is not the compositor's.
    pub fn deliver_trusted(
        &self,
        connection: &HostConnection,
        target: DrawTarget,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if matches!(connection.audience, ConnectionAudience::Other) {
            return Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience));
        }
        if connection.owns(target) {
            self.engine.deliver_trusted(target, connection.audience)
        } else {
            Ok(Vec::new())
        }
    }
}

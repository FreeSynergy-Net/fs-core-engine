//! Builders shared by the rows of the scene contract.
//!
//! Pattern: Test builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)]

use fs_core_engine_contract::{
    AiMark, BlockName, DisplayText, FrameFace, Geometry, IconName, LookName, Node, NodeId,
    PromptFace, PromptKind, Scene, TrustedLayer,
};

pub fn geometry() -> Geometry {
    Geometry::new(0, 0, 100, 40).unwrap()
}

pub fn node(id: u64, block: &str) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).unwrap(),
        geometry(),
    )
}

pub fn trusted() -> TrustedLayer {
    let frame = FrameFace {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry: Geometry::new(0, 0, 100, 4).unwrap(),
    };
    TrustedLayer::new(
        frame,
        AiMark::Absent,
        Geometry::new(0, 4, 100, 4).unwrap(),
        None,
    )
}

/// A trusted layer with an open prompt at (20, 20, 60, 20).
pub fn trusted_with_prompt(kind: PromptKind) -> TrustedLayer {
    let base = trusted();
    TrustedLayer::new(
        base.frame().unwrap().clone(),
        AiMark::Absent,
        base.safe_zone().unwrap(),
        Some(PromptFace {
            kind,
            title: DisplayText::new("Passphrase").unwrap(),
            geometry: Geometry::new(20, 20, 60, 20).unwrap(),
        }),
    )
}

pub fn scene(root: Node) -> Scene {
    Scene::new(LookName::parse("default").unwrap(), root, trusted())
}

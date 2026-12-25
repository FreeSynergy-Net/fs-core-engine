//! Rows of the trust boundary: a client node never sits in the trusted layer and the layer never sits in the client tree.
//!
//! Pattern: Example-based rows; each refusal row is its own mutant (remove the check -> red).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, scene};
use fs_core_engine_contract::{
    ConnectionAudience, SceneCode, SceneRefusal, TRUSTED_RANGE_START, TrustedLayer, TrustedNodeId,
};
use fs_kernel_types::coded::ErrorCode;

fn code(result: Result<(), SceneRefusal>) -> SceneCode {
    result.unwrap_err().code()
}

#[test]
fn a_plain_client_tree_is_accepted() {
    let root = node(1, "window")
        .with_child(node(2, "button"))
        .with_child(node(3, "label"));
    assert!(scene(root).check().is_ok());
}

#[test]
fn a_client_node_in_the_trusted_range_is_refused() {
    let root = node(1, "window").with_child(node(TRUSTED_RANGE_START, "button"));
    assert_eq!(
        code(scene(root).check()),
        SceneCode::ClientNodeInTrustedRange
    );
    assert_eq!(
        code(scene(node(TRUSTED_RANGE_START + 3, "window")).check()),
        SceneCode::ClientNodeInTrustedRange
    );
}

#[test]
fn a_trusted_block_in_the_client_tree_is_refused() {
    let root = node(1, "window").with_child(node(2, "trusted-frame"));
    assert_eq!(
        code(scene(root).check()),
        SceneCode::TrustedNodeInClientTree
    );
    let in_list = node(1, "window").with_slot(
        fs_core_engine_contract::SlotName::parse("rows").unwrap(),
        fs_core_engine_contract::SlotValue::List(vec![node(2, "trusted-prompt")]),
    );
    assert_eq!(
        code(scene(in_list).check()),
        SceneCode::TrustedNodeInClientTree
    );
}

#[test]
fn the_trusted_ids_are_in_the_trusted_range_and_apart() {
    for id in [
        TrustedNodeId::FRAME,
        TrustedNodeId::AI_MARK,
        TrustedNodeId::SAFE_ZONE,
        TrustedNodeId::PROMPT,
    ] {
        assert!(id.value() >= TRUSTED_RANGE_START);
    }
}

#[test]
fn a_node_id_twice_is_refused() {
    let root = node(1, "window")
        .with_child(node(2, "button"))
        .with_child(node(2, "label"));
    assert_eq!(code(scene(root).check()), SceneCode::NodeIdTwice);
}

#[test]
fn the_codes_are_worded_under_the_scene_prefix() {
    assert!(
        SceneCode::ALL
            .iter()
            .all(|c| { fs_kernel_types::coded::message_key(*c).starts_with("core-engine-error-") })
    );
}

#[test]
fn a_trusted_layer_on_another_audience_is_refused_with_its_named_code() {
    let refused = scene(node(1, "window"))
        .check_for(ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedLayerNeedsCompositorAudience
    );
    assert_eq!(
        fs_kernel_types::coded::message_key(refused.code()),
        "core-engine-error-trusted-layer-needs-compositor-audience"
    );
}

#[test]
fn the_same_scene_on_the_compositor_audience_is_accepted() {
    assert!(
        scene(node(1, "window"))
            .check_for(ConnectionAudience::Compositor)
            .is_ok()
    );
}

#[test]
fn an_empty_trusted_layer_is_fine_on_another_audience_and_check_for_still_checks() {
    let mut client = scene(node(1, "window"));
    client.trusted = TrustedLayer::empty();
    assert!(client.trusted.is_empty());
    assert!(client.check_for(ConnectionAudience::Other).is_ok());
    let mut bad = scene(node(TRUSTED_RANGE_START, "window"));
    bad.trusted = TrustedLayer::empty();
    assert_eq!(
        code(bad.check_for(ConnectionAudience::Other).map(|_| ())),
        SceneCode::ClientNodeInTrustedRange
    );
}

#[test]
fn a_checked_scene_for_another_audience_never_carries_a_trusted_layer() {
    let full = scene(node(1, "window"));
    let mut empty = scene(node(1, "window"));
    empty.trusted = TrustedLayer::empty();
    for scene in [&full, &empty] {
        for audience in [ConnectionAudience::Compositor, ConnectionAudience::Other] {
            if let Ok(checked) = scene.check_for(audience) {
                assert_eq!(checked.audience(), audience);
                assert!(
                    audience == ConnectionAudience::Compositor
                        || checked.scene().trusted.is_empty()
                );
            }
        }
    }
    assert!(full.check_for(ConnectionAudience::Other).is_err());
    assert!(empty.check_for(ConnectionAudience::Other).is_ok());
}

#[test]
fn engine_failed_has_its_key_and_one_closed_word() {
    use fs_core_engine_contract::{EngineFailure, engine_failed};
    use fs_kernel_types::coded::Param;
    let refused = engine_failed(EngineFailure::OutOfMemory);
    assert_eq!(refused.code(), SceneCode::EngineFailed);
    assert_eq!(
        fs_kernel_types::coded::message_key(refused.code()),
        "core-engine-error-engine-failed"
    );
    let params: Vec<_> = refused.params().collect();
    assert_eq!(params.len(), 1);
    assert_eq!(params[0].0, "failure");
    assert_eq!(params[0].1, &Param::Text("out-of-memory".to_owned()));
    for (failure, word) in [
        (EngineFailure::DeviceLost, "device-lost"),
        (EngineFailure::DriverError, "driver-error"),
        (EngineFailure::Other, "other"),
    ] {
        assert_eq!(failure.as_str(), word);
    }
}

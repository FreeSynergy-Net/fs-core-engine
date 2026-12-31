//! Scan rows of the source: no record id or reference type in the crate, a secret only as `Masked`, and no window, record or action
//! field in a gesture event.
//!
//! Pattern: Example-based source scan; each scan has a mutant row proving it sees the forbidden text.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// Words of the source that would put a record or a reference into the scene.
const FORBIDDEN_TYPES: [&str; 5] = [
    "Reference",
    "ObjectId",
    "PersonRef",
    "WindowRef",
    "RecordId",
];

fn sources() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            (
                path.display().to_string(),
                fs::read_to_string(&path).unwrap(),
            )
        })
        .collect()
}

/// The code lines (no comments) that name a forbidden type.
fn offending_lines(text: &str, words: &[&str]) -> Vec<String> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .filter(|line| words.iter().any(|word| line.contains(word)))
        .map(str::to_owned)
        .collect()
}

/// The field names of `struct <name>` in `text`.
fn struct_fields(text: &str, name: &str) -> Vec<String> {
    let start = text
        .find(&format!("pub struct {name} {{"))
        .expect("the struct is in the text");
    text[start..]
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with('}'))
        .filter_map(|line| line.trim().strip_prefix("pub "))
        .filter_map(|rest| rest.split(':').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn no_record_or_reference_type_is_in_the_source() {
    for (path, text) in sources() {
        assert_eq!(
            offending_lines(&text, &FORBIDDEN_TYPES),
            Vec::<String>::new(),
            "{path}"
        );
    }
}

#[test]
fn the_scan_sees_a_record_type() {
    let mutant =
        "use fs_kernel_types::ObjectId;\n// Reference in a comment is fine\npub record: Reference,";
    assert_eq!(offending_lines(mutant, &FORBIDDEN_TYPES).len(), 2);
}

#[test]
fn a_secret_is_only_masked() {
    let node = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/node.rs")).unwrap();
    let start = node.find("pub enum SlotValue").unwrap();
    let variants: Vec<&str> = node[start..]
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with('}'))
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .collect();
    assert_eq!(
        variants,
        [
            "Text(DisplayText),",
            "Number(i64),",
            "Flag(bool),",
            "Picture(PictureName),",
            "List(Vec<Node>),",
            "Masked,",
            "Parts(Vec<crate::parts::PartOutline>),"
        ]
    );
    assert!(variants.contains(&"Masked,"));
}

#[test]
fn a_scene_event_carries_no_window_record_or_action_field() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/event.rs")).unwrap();
    let fields = struct_fields(&text, "SceneEvent");
    assert_eq!(fields, ["node", "gesture"]);
    let gesture_lines = offending_lines(
        &text,
        &["window", "Window", "record", "Record", "action", "Action"],
    );
    assert_eq!(gesture_lines, Vec::<String>::new());
}

#[test]
fn the_field_scan_sees_a_window_field() {
    let mutant = "pub struct SceneEvent {\n    pub node: NodeId,\n    pub window: WindowRef,\n}\n";
    assert_eq!(struct_fields(mutant, "SceneEvent"), ["node", "window"]);
    assert_eq!(
        offending_lines("    pub window: WindowRef,", &["window"]).len(),
        1
    );
}

#[test]
fn a_trusted_event_carries_only_a_node_and_a_gesture() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/event.rs")).unwrap();
    assert_eq!(struct_fields(&text, "TrustedEvent"), ["node", "gesture"]);
}

/// The signatures (whitespace collapsed, up to the opening brace or semicolon) of every function in `text`.
fn signatures(text: &str) -> Vec<String> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.split("fn ")
        .skip(1)
        .map(|chunk| chunk.split(['{', ';']).next().unwrap_or("").to_owned())
        .collect()
}

/// The signatures that return a `CheckedScene`.
fn returning_checked(text: &str) -> Vec<String> {
    signatures(text)
        .into_iter()
        .filter(|sig| {
            sig.split("-> ")
                .nth(1)
                .is_some_and(|ret| ret.contains("CheckedScene"))
        })
        .collect()
}

/// The ways a `CheckedScene` could be made outside `Scene::check_for`: a public field, a `From` impl, or another function that
/// returns it. Empty means the type is sealed.
fn checked_scene_leaks(sources: &[(String, String)]) -> Vec<String> {
    let mut leaks = Vec::new();
    for (path, text) in sources {
        if text
            .lines()
            .any(|l| l.contains("From<") && l.contains("for CheckedScene"))
        {
            leaks.push(format!("{path}: From impl"));
        }
        if let Some(start) = text.find("pub struct CheckedScene") {
            let fields = text[start..]
                .lines()
                .skip(1)
                .take_while(|l| !l.starts_with('}'));
            if fields.filter(|l| l.trim().starts_with("pub ")).count() > 0 {
                leaks.push(format!("{path}: public field"));
            }
        }
        leaks.extend(
            returning_checked(text)
                .into_iter()
                .filter(|sig| !sig.starts_with("check_for("))
                .map(|sig| format!("{path}: fn {sig}")),
        );
    }
    leaks
}

#[test]
fn a_checked_scene_can_only_come_from_check_for() {
    let all = sources();
    assert_eq!(checked_scene_leaks(&all), Vec::<String>::new());
    let count: usize = all
        .iter()
        .map(|(_, text)| returning_checked(text).len())
        .sum();
    assert_eq!(count, 1);
}

#[test]
fn the_checked_scene_scan_sees_a_leak() {
    let mutant = |text: &str| vec![("mutant".to_owned(), text.to_owned())];
    assert_eq!(
        checked_scene_leaks(&mutant("impl From<&Scene> for CheckedScene<'_> {")).len(),
        1
    );
    assert_eq!(
        checked_scene_leaks(&mutant(
            "pub struct CheckedScene<'a> {\n    pub scene: &'a Scene,\n}\n"
        ))
        .len(),
        1
    );
    assert_eq!(
        checked_scene_leaks(&mutant(
            "pub fn new(\n    scene: &Scene,\n) -> CheckedScene<'_> {"
        ))
        .len(),
        1
    );
    assert_eq!(
        checked_scene_leaks(&mutant(
            "pub fn check_for(&self) -> Result<CheckedScene<'_>, E> {"
        ))
        .len(),
        0
    );
}

#[test]
fn the_engine_failed_word_is_closed_and_no_free_text_param_exists() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/refusal.rs")).unwrap();
    let start = text.find("pub enum EngineFailure").unwrap();
    let variants: Vec<&str> = text[start..]
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with('}'))
        .map(str::trim)
        .filter(|line| !line.starts_with("///"))
        .collect();
    assert_eq!(
        variants,
        ["DeviceLost,", "OutOfMemory,", "DriverError,", "Other,"]
    );
    let sigs = signatures(&text);
    assert!(
        sigs.iter()
            .any(|s| s.starts_with("engine_failed(failure: EngineFailure) "))
    );
    assert_eq!(
        text.matches("with_text(").count(),
        1,
        "only the closed failure word is a text param"
    );
    assert!(text.contains("with_text(\"failure\", failure.as_str())"));
}

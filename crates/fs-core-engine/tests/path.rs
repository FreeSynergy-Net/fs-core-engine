//! Rows of the path grammar of a shape: every command reads, a relative command, an arc, a fraction and an implicit repeat are refused with
//! the byte offset of the first bad byte, the 512 command bound holds (513 is refused at the offset of the 513th command).
//!
//! Pattern: Example rows and boundary rows over the parser.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::Param;
use fs_core_engine::{
    DisplayText, PATH_COMMANDS_MAX, PathCommand, SceneCode, TEXT_MAX, parse_path,
};

fn offset_of(text: &str) -> u64 {
    let refused = parse_path(text).unwrap_err();
    assert_eq!(refused.code(), SceneCode::PathBad, "{text}");
    let params: Vec<_> = refused.params().collect();
    match params.as_slice() {
        [("offset", Param::Number(offset))] => *offset,
        other => panic!("the params of {text} are {other:?}"),
    }
}

#[test]
fn every_command_is_read() {
    let path = parse_path("M 0 0 L 10,-20 H 5 V 7 C 1 2 3 4 5 6 Q 1 2 3 4 Z").unwrap();
    assert_eq!(
        path,
        vec![
            PathCommand::MoveTo(0, 0),
            PathCommand::LineTo(10, -20),
            PathCommand::Horizontal(5),
            PathCommand::Vertical(7),
            PathCommand::Cubic([1, 2, 3, 4, 5, 6]),
            PathCommand::Quadratic([1, 2, 3, 4]),
            PathCommand::Close,
        ]
    );
}

#[test]
fn separators_are_optional_around_command_letters() {
    assert_eq!(parse_path("M1,2L3,4Z").unwrap().len(), 3);
}

#[test]
fn a_relative_command_and_an_arc_are_refused_at_their_letter() {
    assert_eq!(offset_of("M 0 0 l 1 1"), 6);
    assert_eq!(offset_of("M 0 0 A 1 1 0 0 0 5 5"), 6);
    assert_eq!(offset_of("M 0 0 a 1 1 0 0 0 5 5"), 6);
}

#[test]
fn a_bad_start_a_fraction_an_exponent_and_an_implicit_repeat_are_refused() {
    assert_eq!(offset_of("L 1 1"), 0);
    assert_eq!(offset_of("M 1.5 2"), 3);
    assert_eq!(offset_of("M 1e3 2"), 3);
    assert_eq!(offset_of("M 1 2 3 4"), 6);
    assert_eq!(offset_of("M 1 -"), 5);
}

#[test]
fn an_empty_or_cut_path_is_refused_at_its_end() {
    assert_eq!(offset_of(""), 0);
    assert_eq!(offset_of("   "), 3);
    assert_eq!(offset_of("M 1"), 3);
}

#[test]
fn a_number_past_the_position_ceiling_is_refused_at_its_start() {
    assert!(parse_path("M 65536 -65536").is_ok());
    assert_eq!(offset_of("M 65537 0"), 2);
}

#[test]
fn the_command_bound_holds() {
    let at_bound = format!("M 0 0{}", " Z".repeat(PATH_COMMANDS_MAX - 1));
    assert_eq!(parse_path(&at_bound).unwrap().len(), PATH_COMMANDS_MAX);
    let past = format!("{at_bound} Z");
    assert_eq!(offset_of(&past), u64::try_from(at_bound.len() + 1).unwrap());
}

#[test]
fn the_text_bound_of_the_slot_comes_before_the_parser() {
    // A path reaches the parser only through a Text slot, and a text past TEXT_MAX never becomes one.
    let longest_ok = "M 0 0 ".to_owned() + &"Z ".repeat((TEXT_MAX - 6) / 2);
    assert!(longest_ok.len() <= TEXT_MAX);
    assert!(DisplayText::new(&longest_ok).is_ok());
    assert_eq!(
        offset_of(&longest_ok),
        u64::try_from(6 + 2 * (PATH_COMMANDS_MAX - 1)).unwrap()
    );
    let too_long = "M".repeat(TEXT_MAX + 1);
    assert_eq!(
        DisplayText::new(&too_long).unwrap_err().code(),
        SceneCode::TextTooLong
    );
}

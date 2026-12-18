mod common;

use railroad::{
    Bypass, Choice, Empty, MultiChoice, Node, Optional, Sequence, Stack, Subsequence, Terminal,
};

use crate::common::boxed;

#[test]
fn sequence_supports_builder_style_composition() {
    let mut sequence = Sequence::default();
    sequence.push('A').push('B').push('C');

    assert_eq!(sequence.into_inner(), vec!['A', 'B', 'C']);
}

#[test]
fn stack_without_return_path_has_no_padding() {
    let terminal = Terminal::new("one".to_owned());
    let width = terminal.width();
    for (stack, expected) in [(Stack::new(vec![]), 0), (Stack::new(vec![terminal]), width)] {
        assert_eq!(stack.width(), expected);
        assert_eq!(stack.compute_geometry().width, expected);
    }
}

#[test]
fn multichoice_supports_push_column_and_into_inner() {
    let mut multichoice = MultiChoice::default();
    multichoice.push_column(vec!['A']);
    multichoice.push_column(vec!['B', 'C']);

    assert_eq!(multichoice.into_inner(), vec![vec!['A'], vec!['B', 'C']]);
}

#[test]
fn multichoice_empty_and_single_column_match_choice_geometry() {
    let empty_choice: Choice<Box<dyn railroad::Node>> = Choice::new(vec![]);
    let empty_multichoice: MultiChoice<Box<dyn railroad::Node>> = MultiChoice::new(vec![]);
    assert_eq!(
        empty_multichoice.entry_height(),
        empty_choice.entry_height()
    );
    assert_eq!(empty_multichoice.height(), empty_choice.height());
    assert_eq!(empty_multichoice.width(), empty_choice.width());

    let choice: Choice<Box<dyn railroad::Node>> = Choice::new(vec![
        boxed(Terminal::new("one".to_owned())),
        boxed(Empty),
        boxed(Terminal::new("three".to_owned())),
    ]);
    let multichoice: MultiChoice<Box<dyn railroad::Node>> = MultiChoice::new(vec![vec![
        boxed(Terminal::new("one".to_owned())),
        boxed(Empty),
        boxed(Terminal::new("three".to_owned())),
    ]]);

    assert_eq!(multichoice.entry_height(), choice.entry_height());
    assert_eq!(multichoice.height(), choice.height());
    assert_eq!(multichoice.width(), choice.width());
}

#[test]
fn subsequence_empty_and_single_child_geometry() {
    let empty = Subsequence::<Empty>::default();
    assert_eq!(
        (empty.width(), empty.height(), empty.entry_height()),
        (0, 0, 0)
    );

    let child = Terminal::new("A".to_owned());
    let expected = (child.width(), child.height(), child.entry_height());
    let single = Subsequence::new(vec![child]);
    assert_eq!(
        (single.width(), single.height(), single.entry_height()),
        expected
    );
}

#[test]
fn bypass_preserves_step_order_and_core() {
    let node = Bypass::new_around(vec!['A', 'B'], 'C', vec!['D', 'E']);
    assert_eq!(node.into_parts(), (vec!['A', 'B'], 'C', vec!['D', 'E']));
    let prefix = Bypass::new_prefix('A', vec!['B', 'C']);
    assert_eq!(prefix.into_parts(), (vec![], 'A', vec!['B', 'C']));
    let suffix = Bypass::new_suffix(vec!['A', 'B'], 'C');
    assert_eq!(suffix.into_parts(), (vec!['A', 'B'], 'C', vec![]));
}

#[test]
fn bypass_single_core_matches_optional_geometry() {
    for child in [boxed(Empty), boxed(Terminal::new("only".to_owned()))] {
        let bypass = Bypass::new_around(vec![], &child, vec![]);
        let optional = Optional::new(&child);
        assert_eq!(bypass.entry_height(), optional.entry_height());
        assert_eq!(bypass.height(), optional.height());
        assert_eq!(bypass.width(), optional.width());
    }
}

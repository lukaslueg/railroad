mod common;

use railroad::{
    Bypass, Choice, Debug, Diagram, Empty, HasAttributes, MultiChoice, Node, Optional, Stack,
    Subsequence, Terminal, attr_name, attr_value,
};

use crate::common::boxed;

fn demo_stack_with_narrow_child() -> railroad::Sequence<Box<dyn Node>> {
    railroad::Sequence::new(vec![
        boxed(railroad::SimpleStart),
        boxed(Stack::new(vec![boxed(Empty), boxed(Debug::new(5, 25, 4))])),
        boxed(railroad::SimpleEnd),
    ])
}

#[test]
fn sequence_supports_builder_style_composition() {
    let mut sequence: railroad::Sequence<Box<dyn railroad::Node>> = railroad::Sequence::default();
    sequence
        .push(boxed(railroad::Start))
        .push(boxed(Terminal::new("middle".to_owned())))
        .push(boxed(railroad::End));

    let svg = Diagram::new(sequence).to_string();

    assert!(svg.contains("class=\"sequence\""));
    assert!(svg.contains("middle"));
    assert!(svg.matches("<path").count() >= 3);
}

#[test]
fn stack_and_choice_render_container_markup_and_children() {
    let mut stack = Stack::new(vec![
        Terminal::new("top".to_owned()),
        Terminal::new("bottom".to_owned()),
    ]);
    stack
        .attr(attr_name!("data-layout"))
        .or_insert(attr_value!("stack"));
    let stack_svg = Diagram::new(stack).to_string();
    assert!(stack_svg.contains("class=\"stack\""));
    assert!(stack_svg.contains("data-layout=\"stack\""));
    assert!(stack_svg.contains("top"));
    assert!(stack_svg.contains("bottom"));

    let mut choice: Choice<Box<dyn railroad::Node>> = Choice::new(vec![
        boxed(Terminal::new("one".to_owned())),
        boxed(Terminal::new("two".to_owned())),
        boxed(Empty),
    ]);
    choice
        .attr(attr_name!("data-layout"))
        .or_insert(attr_value!("choice"));
    let choice_svg = Diagram::new(choice).to_string();
    assert!(choice_svg.contains("class=\"choice\""));
    assert!(choice_svg.contains("data-layout=\"choice\""));
    assert!(choice_svg.contains("one"));
    assert!(choice_svg.contains("two"));
    assert!(choice_svg.matches("<path").count() >= 3);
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
fn stack_inter_child_connector_stops_at_narrow_child_entry() {
    let svg = Diagram::new(demo_stack_with_narrow_child()).to_string();

    assert!(svg.contains(
        "<path d=\" M 59 15 a 12 12 0 0 1 12 12 v 0 a 12 12 0 0 1 -12 12 h 0 a 12 12 0 0 0 -12 12 v 0 v 0 a 12 12 0 0 0 12 12\"/>"
    ));
    assert!(!svg.contains(
        "<path d=\" M 59 15 a 12 12 0 0 1 12 12 v 0 a 12 12 0 0 1 -12 12 h 0 a 12 12 0 0 0 -12 12 v 0 v 0 a 12 12 0 0 0 12 12 h 12\"/>"
    ));
    assert!(svg.contains("<rect x=\"59\" y=\"58\" height=\"25\" width=\"4\""));
}

#[test]
fn multichoice_renders_container_markup_and_children() {
    let mut multichoice: MultiChoice<Box<dyn railroad::Node>> = MultiChoice::new(vec![
        vec![
            boxed(Terminal::new("red".to_owned())),
            boxed(Terminal::new("blue".to_owned())),
        ],
        vec![boxed(Terminal::new("green".to_owned()))],
    ]);
    multichoice
        .attr(attr_name!("data-layout"))
        .or_insert(attr_value!("multichoice"));

    let svg = Diagram::new(multichoice).to_string();

    assert!(svg.contains("class=\"multichoice\""));
    assert!(svg.contains("data-layout=\"multichoice\""));
    assert!(svg.contains("red"));
    assert!(svg.contains("blue"));
    assert!(svg.contains("green"));
    assert!(svg.matches("<path").count() >= 5);
}

#[test]
fn multichoice_supports_push_column_and_into_inner() {
    let mut multichoice = MultiChoice::default();
    multichoice.push_column(vec![Terminal::new("one".to_owned())]);
    multichoice.push_column(vec![
        Terminal::new("two".to_owned()),
        Terminal::new("three".to_owned()),
    ]);

    let columns = multichoice.into_inner();

    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].len(), 1);
    assert_eq!(columns[1].len(), 2);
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

mod common;

use railroad::{
    Comment, Diagram, HasAttributes, HorizontalGrid, NonTerminal, Terminal, attr_name, attr_value,
};

use crate::common::boxed;

#[test]
fn text_nodes_escape_content_and_forward_representative_attributes() {
    let mut terminal = Terminal::new("A < B".to_owned());
    terminal
        .attr(attr_name!("data-token"))
        .or_insert(attr_value!("term"));

    let mut non_terminal = NonTerminal::new("expr & tail".to_owned());
    non_terminal
        .attr(attr_name!("data-role"))
        .or_insert(attr_value!("rule"));

    let mut comment = Comment::new("note > detail".to_owned());
    comment
        .attr(attr_name!("data-note"))
        .or_insert(attr_value!("commentary"));

    let svg = Diagram::new(HorizontalGrid::new(vec![
        boxed(terminal),
        boxed(non_terminal),
        boxed(comment),
    ]))
    .to_string();

    assert!(svg.contains("class=\"terminal\""));
    assert!(svg.contains("class=\"nonterminal\""));
    assert!(svg.contains("class=\"comment\""));
    assert!(svg.contains("A &lt; B"));
    assert!(svg.contains("expr &amp; tail"));
    assert!(svg.contains("note &gt; detail"));
    assert!(svg.contains("data-token=\"term\""));
    assert!(svg.contains("data-role=\"rule\""));
    assert!(svg.contains("data-note=\"commentary\""));
}

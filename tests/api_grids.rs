mod common;

use railroad::{
    Comment, Diagram, HasAttributes, HorizontalGrid, Terminal, VerticalGrid, attr_name, attr_value,
};

#[test]
fn vertical_and_horizontal_grids_render_their_children() {
    let mut vertical = VerticalGrid::new(vec![
        Terminal::new("row one".to_owned()),
        Terminal::new("row two".to_owned()),
    ]);
    vertical
        .attr(attr_name!("data-layout"))
        .or_insert(attr_value!("vertical"));
    let vertical_svg = Diagram::new(vertical).to_string();
    assert!(vertical_svg.contains("class=\"verticalgrid\""));
    assert!(vertical_svg.contains("data-layout=\"vertical\""));
    assert!(vertical_svg.contains("row one"));
    assert!(vertical_svg.contains("row two"));

    let mut horizontal = HorizontalGrid::new(vec![
        Comment::new("left".to_owned()),
        Comment::new("right".to_owned()),
    ]);
    horizontal
        .attr(attr_name!("data-layout"))
        .or_insert(attr_value!("horizontal"));
    let horizontal_svg = Diagram::new(horizontal).to_string();
    assert!(horizontal_svg.contains("class=\"horizontalgrid\""));
    assert!(horizontal_svg.contains("data-layout=\"horizontal\""));
    assert!(horizontal_svg.contains("left"));
    assert!(horizontal_svg.contains("right"));
}

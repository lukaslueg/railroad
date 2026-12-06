mod common;

use railroad::{
    DEFAULT_CSS, Diagram, HasAttributes, Node, NodeGeometry, Start, Terminal, Theme, attr_name,
    attr_value, element_name, svg,
};
use std::{fmt, io};

use crate::common::{basic_sequence, render_svg};

#[test]
fn diagram_includes_stylesheets_attributes_and_extra_elements() {
    let mut diagram = Diagram::new_with_stylesheet(basic_sequence(), &Theme::Light);
    diagram.add_css(".accent { fill: rebeccapurple; }");
    diagram.add_element(svg::Element::new(element_name!("defs")).add(
        svg::Element::new(element_name!("marker")).set(attr_name!("id"), attr_value!("arrow")),
    ));
    diagram
        .attr(attr_name!("data-kind"))
        .or_insert(attr_value!("demo"));

    let svg = diagram.to_string();

    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("class=\"railroad railroad-themed railroad-theme-light\""));
    assert!(svg.contains("viewBox=\"0 0 "));
    assert!(svg.contains("data-kind=\"demo\""));
    assert!(svg.contains(svg::encode_minimal(DEFAULT_CSS).as_ref()));
    assert!(svg.contains(".accent { fill: rebeccapurple; }"));
    assert!(svg.contains("<defs>"));
    assert!(svg.contains("id=\"arrow\""));
    assert!(svg.contains("class=\"railroad_canvas\""));
}

#[test]
fn theme_selection_replaces_the_root_class_independently_of_css() {
    let mut diagram = Diagram::new(basic_sequence());
    let unstyled = diagram.to_string();
    assert!(unstyled.contains("class=\"railroad\""));
    assert!(!unstyled.contains("<style"));

    diagram.set_theme(Theme::Coal);
    assert!(
        diagram
            .to_string()
            .contains("class=\"railroad railroad-themed railroad-theme-coal\"")
    );
    assert!(!diagram.to_string().contains("<style"));

    diagram.add_css(".railroad-theme-dark path { stroke: navy; }");
    diagram.set_theme(Theme::Dark);
    let dark = diagram.to_string();
    assert!(dark.contains("class=\"railroad railroad-themed railroad-theme-dark\""));
    assert!(dark.contains(".railroad-theme-dark path { stroke: navy; }"));
    assert_eq!(dark.matches("<style ").count(), 1);
    assert!(
        diagram
            .draw(0, 0, svg::HDir::LTR)
            .to_string()
            .contains("class=\"railroad railroad-themed railroad-theme-dark\"")
    );

    diagram.set_theme(Theme::Dark);
    assert_eq!(diagram.to_string(), dark);
}

#[test]
fn embedding_bundled_css_preserves_the_selected_theme() {
    let mut diagram = Diagram::new(basic_sequence());
    diagram.set_theme(Theme::Dark);
    diagram.embed_bundled_css();
    let svg = diagram.to_string();
    assert!(svg.contains("class=\"railroad railroad-themed railroad-theme-dark\""));
    assert!(svg.contains(svg::encode_minimal(DEFAULT_CSS).as_ref()));
    assert_eq!(svg.matches("<style ").count(), 1);

    diagram.embed_bundled_css();
    assert_eq!(diagram.to_string(), svg);
}

#[test]
fn adding_bundled_stylesheet_again_only_changes_the_theme() {
    let mut diagram = Diagram::new_with_stylesheet(basic_sequence(), &Theme::Coal);
    diagram.add_css("svg.railroad path { stroke: navy; }");
    let coal = diagram.to_string();
    diagram.add_stylesheet(&Theme::Dark);
    let expected = coal.replacen(
        "class=\"railroad railroad-themed railroad-theme-coal\"",
        "class=\"railroad railroad-themed railroad-theme-dark\"",
        1,
    );
    assert_ne!(expected, coal);
    assert_eq!(diagram.to_string(), expected);
}

#[test]
fn diagram_write_matches_display_output() {
    let diagram = Diagram::with_default_css(Terminal::new("write".to_owned()));
    let expected = diagram.to_string();

    let mut buf = Vec::new();
    diagram.write(&mut buf).unwrap();

    assert_eq!(String::from_utf8(buf).unwrap(), expected);
}

#[test]
fn diagram_write_returns_render_error_before_writing() {
    struct InvalidTag;

    impl Node for InvalidTag {
        fn entry_height(&self) -> i64 {
            0
        }

        fn height(&self) -> i64 {
            0
        }

        fn width(&self) -> i64 {
            0
        }

        fn draw(&self, _: i64, _: i64, _: svg::HDir) -> svg::Element {
            svg::Element::new(element_name!("g"))
        }

        fn render_with_geometry(
            &self,
            out: &mut svg::Renderer<'_>,
            _: i64,
            _: i64,
            _: svg::HDir,
            _: &NodeGeometry,
        ) -> fmt::Result {
            out.start_element("bad tag")?.finish_empty()
        }
    }

    let mut output = b"existing content".to_vec();
    let error = Diagram::new(InvalidTag).write(&mut output).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Other);
    assert_eq!(output, b"existing content");
}

#[test]
fn diagram_write_propagates_writer_error() {
    let mut output: &mut [u8] = &mut [];
    let error = Diagram::new(Start).write(&mut output).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WriteZero);
}

#[test]
fn diagram_into_inner_returns_root_node() {
    let root = Terminal::new("inner".to_owned());
    let expected = render_svg(Terminal::new("inner".to_owned()));

    let svg = render_svg(Diagram::new(root).into_inner());

    assert_eq!(svg, expected);
}

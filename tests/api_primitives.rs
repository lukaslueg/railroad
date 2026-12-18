use railroad::{
    Continuation, ContinuationEnd, ContinuationStart, Debug, Diagram, Empty, End, Node,
    NodeCollection, NodeGeometry, SimpleEnd, SimpleStart, Start, Theme, attr_name, attr_value,
    element_name, svg,
};

use crate::common::boxed;

mod common;

#[test]
fn theme_helpers_preserve_theme_and_render_safety() {
    assert_eq!(Theme::Light.to_dark(), Theme::Dark);
    assert_eq!(Theme::LightRendersafe.to_dark(), Theme::DarkRendersafe);
    assert_eq!(Theme::Dark.to_light(), Theme::Light);
    assert_eq!(Theme::DarkRendersafe.to_light(), Theme::LightRendersafe);
    assert!(Theme::Light.is_light());
    assert!(Theme::LightRendersafe.is_light());
    assert!(!Theme::Dark.is_light());

    assert!(Theme::Rust.is_light());
    assert_eq!(Theme::Rust.to_light(), Theme::Rust);
    assert_eq!(Theme::Rust.to_dark(), Theme::Dark);
    for theme in [Theme::Coal, Theme::Navy, Theme::Ayu] {
        assert!(!theme.is_light());
        assert_eq!(theme.to_dark(), theme);
        assert_eq!(theme.to_light(), Theme::Light);
    }
}

#[test]
fn node_defaults_and_collection_helpers_follow_the_public_contract() {
    struct LeafNode;

    impl Node for LeafNode {
        fn entry_height(&self) -> i64 {
            3
        }

        fn height(&self) -> i64 {
            9
        }

        fn width(&self) -> i64 {
            15
        }

        fn draw(&self, x: i64, y: i64, h_dir: svg::HDir) -> svg::Element {
            let direction = match h_dir {
                svg::HDir::LTR => attr_value!("ltr"),
                svg::HDir::RTL => attr_value!("rtl"),
            };
            svg::Element::new(element_name!("leaf"))
                .set(attr_name!("data-x"), x.into())
                .set(attr_name!("data-y"), y.into())
                .set(attr_name!("data-hdir"), direction)
        }
    }

    let geo = LeafNode.compute_geometry();
    assert_eq!(geo.entry_height, 3);
    assert_eq!(geo.height, 9);
    assert_eq!(geo.width, 15);
    assert!(geo.children.is_empty());

    let drawn = LeafNode
        .draw_with_geometry(7, 11, svg::HDir::RTL, &geo)
        .to_string();
    assert!(drawn.contains("<leaf"));
    assert!(drawn.contains("data-hdir=\"rtl\""));

    let mut rendered = String::new();
    let mut renderer = svg::Renderer::new(&mut rendered);
    LeafNode
        .render(&mut renderer, 7, 11, svg::HDir::RTL)
        .unwrap();
    assert!(rendered.contains("data-x=\"7\""));
    assert!(rendered.contains("data-y=\"11\""));
    assert!(rendered.contains("data-hdir=\"rtl\""));

    let nodes: Vec<Box<dyn Node>> = vec![boxed(Start), boxed(SimpleStart), boxed(End)];
    assert_eq!(nodes.iter().max_entry_height(), 10);
    assert_eq!(nodes.iter().max_height_below_entry(), 10);
    assert_eq!(nodes.iter().max_width(), 20);
    assert_eq!(nodes.iter().total_width(), 55);
    assert_eq!(nodes.iter().total_height(), 50);

    let geo = NodeGeometry {
        entry_height: 4,
        height: 9,
        width: 1,
        children: vec![],
    };
    assert_eq!(geo.height_below_entry(), 5);
}

#[test]
fn built_in_primitives_render_distinct_markup() {
    let svg = Diagram::new(railroad::Sequence::new(vec![
        boxed(Start),
        boxed(SimpleStart),
        boxed(Debug::new(4, 10, 12)),
        boxed(SimpleEnd),
        boxed(End),
        boxed(Empty),
        boxed(ContinuationStart),
        boxed(Continuation),
        boxed(ContinuationEnd),
    ]))
    .to_string();

    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("class=\"debug\""));
    assert!(svg.contains("stroke: red"));
    for class in ["continuation-start", "continuation", "continuation-end"] {
        assert!(svg.contains(&format!("class=\"{class}\"")));
    }
    assert_eq!(Empty.entry_height(), 0);
    assert_eq!(Empty.height(), 0);
    assert_eq!(Empty.width(), 0);
}

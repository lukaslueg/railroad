use railroad::{
    Alignment, Annotation, Comment, Diagram, Empty, HasAttributes, HorizontalAlignment, LabeledBox,
    Link, LinkTarget, Node, Optional, Terminal, VerticalAlignment, attr_name, attr_value, svg,
};

#[test]
fn link_wraps_inner_node_and_emits_target_attributes() {
    let mut link = Link::new(
        Terminal::new("docs".to_owned()),
        "https://example.com/?a=1&b=2".to_owned(),
    );
    link.set_target(Some(LinkTarget::Parent));
    link.attr(attr_name!("data-kind"))
        .or_insert(attr_value!("external"));

    let svg = Diagram::new(link).to_string();

    assert!(svg.contains("<a "));
    assert!(svg.contains("xlink:href=\"https://example.com/?a=1&amp;b=2\""));
    assert!(svg.contains("target=\"_parent\""));
    assert!(svg.contains("class=\"link\""));
    assert!(svg.contains("data-kind=\"external\""));
    assert!(svg.contains("docs"));
}

#[test]
fn alignment_positions_child() {
    // Observe the arguments a downstream Node receives, independent of SVG markup.
    #[derive(Default)]
    struct Child(std::cell::Cell<Option<(i64, i64, svg::HDir)>>);

    impl Node for Child {
        fn width(&self) -> i64 {
            28
        }
        fn height(&self) -> i64 {
            22
        }
        fn entry_height(&self) -> i64 {
            11
        }

        fn draw(&self, x: i64, y: i64, dir: svg::HDir) -> svg::Element {
            self.0.set(Some((x, y, dir)));
            Empty.draw(x, y, dir)
        }
    }

    let child = Child::default();
    let node = Alignment::new(
        &child,
        48,
        42,
        HorizontalAlignment::Start,
        VerticalAlignment::Bottom,
        false,
    );
    let geo = node.compute_geometry();
    assert_eq!((geo.width, geo.height, geo.entry_height), (48, 42, 31));
    for (dir, dx) in [(svg::HDir::LTR, 0), (svg::HDir::RTL, 20)] {
        let _ = node.draw(7, 9, dir);
        assert_eq!(child.0.take(), Some((7 + dx, 9 + 20, dir)));
    }
}

#[test]
fn alignment_does_not_shrink_child() {
    let child = Terminal::new("x".to_owned());
    for minimum in [-1, 0, 1] {
        let node = Alignment::new(
            &child,
            minimum,
            minimum,
            HorizontalAlignment::End,
            VerticalAlignment::Bottom,
            false,
        );
        assert_eq!(node.width(), child.width());
        assert_eq!(node.height(), child.height());
        assert_eq!(node.entry_height(), child.entry_height());
    }
}

#[test]
fn alignment_can_connect_padding() {
    for connect_rails in [false, true] {
        let node = Alignment::new(
            Empty,
            100,
            0,
            HorizontalAlignment::Start,
            VerticalAlignment::Top,
            connect_rails,
        );
        let mut rendered = String::new();
        node.render(&mut svg::Renderer::new(&mut rendered), 0, 0, svg::HDir::LTR)
            .unwrap();
        // A debug overlay can add its own path even when rails are disabled.
        let has_rail = rendered
            .lines()
            .any(|line| line.starts_with("<path ") && !line.contains(r#"class="debug""#));
        assert_eq!(has_rail, connect_rails);
    }
}

#[test]
fn default_optional_matches_explicit_empty_child() {
    assert_eq!(
        Diagram::new(Optional::<Empty>::default()).to_string(),
        Diagram::new(Optional::new(Empty)).to_string(),
    );
}

#[test]
fn labeled_box_without_label_avoids_reserved_label_space() {
    let unlabeled = LabeledBox::without_label(Terminal::new("body".to_owned()));
    let labeled = LabeledBox::new(
        Terminal::new("body".to_owned()),
        Comment::new("group".to_owned()),
    );

    assert!(unlabeled.height() < labeled.height());
}

#[test]
fn annotation_renders_the_supplied_box_and_label() {
    let node = Annotation::new(LabeledBox::new(
        Terminal::new("body".to_owned()),
        Comment::new("Custom label".to_owned()),
    ));
    let svg = node.draw(0, 0, svg::HDir::LTR).to_string();

    assert!(svg.contains("class=\"annotation-marker\""));
    assert!(svg.contains("class=\"annotation-connector\""));
    assert!(svg.contains("class=\"labeledbox\""));
    assert!(svg.contains("body") && svg.contains("Custom label"));
    assert!(svg.contains("class=\"annotation-symbol\""));
    assert!(!svg.contains("annotation-direction"));
}

#[test]
fn annotation_arrows_follow_the_local_reading_direction() {
    // With a direction-independent body, looking behind on the return rail
    // should give the same marker as looking ahead on the forward rail.
    let render = |node: &dyn Node, dir| {
        let mut svg = String::new();
        node.render(&mut svg::Renderer::new(&mut svg), 0, 0, dir)
            .unwrap();
        assert!(svg.contains(r#"class="annotation-direction""#));
        assert!(!svg.contains(r#"class="annotation-symbol""#));
        svg
    };
    let body = LabeledBox::without_label(Terminal::new("body".to_owned()));
    let ahead = Annotation::new_ahead(&body);
    let behind = Annotation::new_behind(&body);

    let forward = render(&ahead, svg::HDir::LTR);
    let reverse = render(&ahead, svg::HDir::RTL);
    assert_ne!(forward, reverse);
    assert_eq!(forward, render(&behind, svg::HDir::RTL));
    assert_eq!(reverse, render(&behind, svg::HDir::LTR));
}

use railroad::{
    AttributeName, AttributeValue, Attributes, attr_name, attr_value, element_name, svg,
};
use std::fmt;

#[test]
fn element_names_validate_literals_and_runtime_names() {
    let literal = element_name!("prefix:名");
    let runtime = svg::ElementName::new("prefix:名").unwrap();
    let owned = svg::ElementName::try_from(String::from("prefix:名")).unwrap();
    assert_eq!(literal, runtime);
    assert_eq!(literal, owned);
    assert_eq!(literal.as_str(), "prefix:名");
    assert_eq!(
        svg::Element::new(owned)
            .set(attr_name!("xmlns:prefix"), attr_value!("urn:example"))
            .to_string(),
        "<prefix:名 xmlns:prefix=\"urn:example\"/>\n"
    );

    let mut output = String::new();
    let mut renderer = svg::Renderer::new(&mut output);
    let mut tag = renderer.start_element(runtime.as_str()).unwrap();
    tag.attr(attr_name!("xmlns:prefix"), attr_value!("urn:example"));
    tag.finish().unwrap();
    renderer.end_element(runtime.as_str()).unwrap();
    assert_eq!(
        output,
        "<prefix:名 xmlns:prefix=\"urn:example\">\n</prefix:名>\n"
    );
}

#[test]
fn structured_content_encodes_line_breaks_and_raw_content_is_unchanged() {
    assert_eq!(
        svg::encode_minimal("first\r\n\nsecond\rtail"),
        "first&#10;&#10;second&#10;tail"
    );

    let raw = "<g>\n\n\0\u{ffff}</g>\n";
    assert_eq!(
        svg::Element::new(element_name!("g"))
            .raw_text(raw)
            .to_string(),
        format!("<g>\n{raw}</g>\n")
    );
    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);
    renderer.write_raw(raw).unwrap();
    renderer.write_display(raw).unwrap();
    renderer.raw_text_element("g", raw, |_| Ok(())).unwrap();
    assert_eq!(out, format!("{raw}{raw}<g>\n{raw}</g>\n"));
}

#[test]
fn renderer_escapes_content_and_rejects_invalid_tag_names() {
    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);
    renderer
        .text_element("text", "a < b & c", |tag| {
            tag.attr(attr_name!("data-note"), attr_value!("\"quoted\" & tagged"));
            Ok(())
        })
        .unwrap();
    renderer
        .raw_text_element("style", "text { fill: red < blue; }", |tag| {
            tag.attr(attr_name!("type"), attr_value!("text/css"));
            Ok(())
        })
        .unwrap();

    assert!(out.contains("<text data-note=\"&quot;quoted&quot; &amp; tagged\">"));
    assert!(out.contains("a &lt; b &amp; c</text>"));
    assert!(out.contains("text { fill: red < blue; }</style>"));

    let mut sink = String::new();
    let mut renderer = svg::Renderer::new(&mut sink);
    for name in ["1bad", "bad tag", ":g", "p:", "p:1g", "a:b:c", "xmlns:g"] {
        assert_eq!(svg::ElementName::new(name), Err(svg::InvalidElementName));
        assert!(svg::ElementName::try_from(name.to_owned()).is_err());
        assert!(renderer.start_element(name).is_err(), "{name:?}");
        assert!(renderer.end_element(name).is_err(), "{name:?}");
    }
    assert!(sink.is_empty());
}

#[test]
fn start_tag_attr_hashmap_preserves_order_when_attributes_spill() {
    let attrs = Attributes::from([
        (attr_name!("z"), attr_value!("<&")),
        (attr_name!("f"), attr_value!("6")),
        (attr_name!("d"), attr_value!("4")),
        (attr_name!("b"), attr_value!("2")),
        (attr_name!("a"), attr_value!("1")),
        (attr_name!("c"), attr_value!("3")),
        (attr_name!("e"), attr_value!("5")),
    ]);

    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);
    let mut tag = renderer.start_element("g").unwrap();
    tag.attr(attr_name!("z"), attr_value!("old"));
    tag.attr_hashmap(&attrs);
    tag.finish_empty().unwrap();

    assert_eq!(
        out,
        "<g z=\"&lt;&amp;\" a=\"1\" b=\"2\" c=\"3\" d=\"4\" e=\"5\" f=\"6\"/>\n"
    );
}

#[test]
fn start_tag_accepts_checked_runtime_attributes() {
    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);
    let mut tag = renderer.start_element("g").unwrap();
    let name = String::from("data-id");
    let value = String::from("a&b");
    tag.attr(
        AttributeName::new(&name).unwrap(),
        AttributeValue::try_from(value).unwrap(),
    );
    tag.finish_empty().unwrap();

    assert_eq!(out, "<g data-id=\"a&amp;b\"/>\n");
}

#[test]
fn element_sets_validated_attributes_in_key_order() {
    let name = AttributeName::new("data-note").unwrap();
    let value = AttributeValue::new("<&").unwrap();
    let element = svg::Element::new(element_name!("g"))
        .set(attr_name!("id"), attr_value!("before"))
        .set_all([
            (attr_name!("id"), attr_value!("after")),
            (attr_name!("z"), attr_value!("5")),
            (attr_name!("d"), attr_value!("4")),
            (attr_name!("b"), attr_value!("2")),
            (name, value),
            (attr_name!("a"), attr_value!("1")),
            (attr_name!("c"), attr_value!("3")),
        ]);

    assert_eq!(
        element.to_string(),
        "<g a=\"1\" b=\"2\" c=\"3\" d=\"4\" data-note=\"&lt;&amp;\" id=\"after\" z=\"5\"/>\n"
    );
}

#[test]
fn renderer_path_preserves_markup() {
    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);
    let path = svg::PathData::new(svg::HDir::LTR)
        .move_to(0, -2)
        .horizontal(5);

    renderer.path(&svg::PathData::new(svg::HDir::LTR)).unwrap();
    renderer.path(&path).unwrap();

    assert_eq!(out, "<path d=\"\"/>\n<path d=\" M 0 -2 h 5\"/>\n");
}

#[test]
fn renderer_path_propagates_writer_errors() {
    struct LimitedWriter(usize);

    impl fmt::Write for LimitedWriter {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            self.0 = self.0.checked_sub(text.len()).ok_or(fmt::Error)?;
            Ok(())
        }
    }

    let path = svg::PathData::new(svg::HDir::LTR).move_to(0, -2);
    let markup_len = "<path d=\" M 0 -2\"/>\n".len();
    for limit in 0..markup_len {
        let mut writer = LimitedWriter(limit);
        assert_eq!(svg::Renderer::new(&mut writer).path(&path), Err(fmt::Error));
    }
}

#[test]
fn path_with_class_rejects_invalid_class_before_writing() {
    let path = svg::PathData::new(svg::HDir::LTR)
        .move_to(0, 0)
        .horizontal(5);
    let mut out = String::new();
    let mut renderer = svg::Renderer::new(&mut out);

    assert!(renderer.path_with_class(&path, "bad\0class").is_err());
    renderer.path_with_class(&path, "fallback").unwrap();

    assert_eq!(out, "<path d=\" M 0 0 h 5\" class=\"fallback\"/>\n");
}

#[test]
fn start_tag_replaces_attributes_and_escapes_final_values() {
    for empty in [false, true] {
        let mut out = String::new();
        let mut renderer = svg::Renderer::new(&mut out);
        let mut tag = renderer.start_element("g").unwrap();
        tag.attr(attr_name!("b"), attr_value!("old"));
        tag.attr(attr_name!("a"), attr_value!("kept"));
        tag.attr(attr_name!("b"), attr_value!("<&\"'"));
        if empty {
            tag.finish_empty().unwrap();
        } else {
            tag.finish().unwrap();
        }
        assert_eq!(
            out,
            format!(
                "<g b=\"&lt;&amp;&quot;&#x27;\" a=\"kept\"{}\n",
                if empty { "/>" } else { ">" },
            )
        );
    }
}

#[test]
fn path_data_tracks_direction_and_arrowhead_shape() {
    let ltr = svg::PathData::new(svg::HDir::LTR)
        .move_to(0, 0)
        .horizontal(60)
        .arc(12, svg::Arc::WestToSouth)
        .to_string();
    let rtl = svg::PathData::new(svg::HDir::RTL)
        .move_to(0, 0)
        .horizontal(60)
        .to_string();

    assert_eq!(svg::HDir::LTR.invert(), svg::HDir::RTL);
    assert!(ltr.contains(" M 0 0 h 60"));
    assert!(ltr.contains(" l -5 -5 m 0 10 l 5 -5"));
    assert!(ltr.contains(" a 12 12 0 0 1 12 12"));
    assert!(rtl.contains(" l 5 -5 m 0 10 l -5 -5"));
    assert_ne!(ltr, rtl);
}

#[test]
fn vertical_arrowheads_follow_segment_sign_and_reading_direction() {
    for (direction, height, expected) in [
        (
            svg::HDir::LTR,
            51,
            " M 0 0 v 51 m 0 -22 l -5 -5 m 10 0 l -5 5 m 0 22 h 7",
        ),
        (
            svg::HDir::RTL,
            51,
            " M 0 0 v 51 m 0 -22 l -5 5 m 10 0 l -5 -5 m 0 22 h 7",
        ),
        (
            svg::HDir::LTR,
            -51,
            " M 0 0 v -51 m 0 28 l -5 5 m 10 0 l -5 -5 m 0 -28 h 7",
        ),
        (
            svg::HDir::RTL,
            -51,
            " M 0 0 v -51 m 0 28 l -5 -5 m 10 0 l -5 5 m 0 -28 h 7",
        ),
    ] {
        let path = svg::PathData::new(direction)
            .move_to(0, 0)
            .vertical(height)
            .horizontal(7)
            .to_string();
        assert_eq!(path, expected, "{direction:?}, height {height}");
    }
}

#[test]
fn short_vertical_segments_have_no_arrowheads_in_either_direction() {
    for direction in [svg::HDir::LTR, svg::HDir::RTL] {
        for height in [-50, -49, 0, 49, 50] {
            assert_eq!(
                svg::PathData::new(direction).vertical(height).to_string(),
                format!(" v {height}"),
            );
        }
    }
}

#[test]
fn element_serializes_children_text_and_siblings() {
    let xml = svg::Element::new(element_name!("g"))
        .set(attr_name!("id"), attr_value!("root"))
        .text("5 < 6")
        .add(
            svg::Element::new(element_name!("path"))
                .set(attr_name!("data-kind"), attr_value!("child")),
        )
        .append(svg::Element::new(element_name!("desc")).raw_text("trusted <raw>"))
        .to_string();

    assert!(xml.contains("<g id=\"root\">"));
    assert!(xml.contains("5 &lt; 6"));
    assert!(xml.contains("<path data-kind=\"child\"/>"));
    assert!(xml.contains("<desc>\ntrusted <raw></desc>"));
}

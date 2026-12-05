use railroad::{
    AttributeName, AttributeValue, Empty, HasAttributes, Link, Node, Terminal, attr_name,
    attr_value, svg,
};

#[test]
fn literal_and_runtime_names_access_the_same_entry() {
    let mut node = Terminal::new("item".to_owned());
    node.attr(attr_name!("data-名"))
        .or_insert(attr_value!("original"));
    node.try_attr("data-名")
        .unwrap()
        .and_modify(|value| *value += AttributeValue::try_from(String::from("<&\"")).unwrap());
    assert!(node.try_attr("foo bar").is_err());

    let mut streamed = String::new();
    node.render(&mut svg::Renderer::new(&mut streamed), 0, 0, svg::HDir::LTR)
        .unwrap();
    let drawn = node.draw(0, 0, svg::HDir::LTR).to_string();
    for output in [streamed, drawn] {
        assert_eq!(output.matches("data-名=").count(), 1);
        assert!(output.contains("data-名=\"original&lt;&amp;&quot;\""));
        assert!(!output.contains("foo bar"));
    }
}

#[test]
fn names_follow_xml_qualified_name_syntax() {
    for name in [
        "_a",
        "xml:lang",
        "xmlns:xlink",
        "railroad:type",
        "名:字",
        "a\u{301}",
        "\u{EFFFF}",
    ] {
        assert_eq!(AttributeName::new(name).unwrap().as_str(), name);
    }
    for name in [
        "",
        "foo bar",
        "a&b",
        "9name",
        "a:9b",
        ":b",
        "a:",
        "a:b:c",
        "\u{301}a",
        "\u{F0000}",
    ] {
        assert!(AttributeName::new(name).is_err(), "{name:?}");
        assert!(
            AttributeName::try_from(String::from(name)).is_err(),
            "{name:?}"
        );
    }
}

#[test]
fn values_follow_xml_character_rules() {
    const VALUE: AttributeValue = AttributeValue::from_static("\t\n\r <&\"'東京\u{10FFFF}");
    assert_eq!(AttributeValue::new(VALUE.as_str()).unwrap(), VALUE);
    for value in ["\0", "\u{000B}", "\u{001B}", "\u{FFFE}", "\u{FFFF}"] {
        assert!(AttributeValue::new(value).is_err(), "{value:?}");
        assert!(
            AttributeValue::try_from(String::from(value)).is_err(),
            "{value:?}"
        );
    }
    assert!(Link::try_new(Empty, "https://example.com/\0".to_owned()).is_err());
}

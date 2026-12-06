#![cfg(feature = "resvg")]

use railroad::{
    Diagram, Terminal, Theme,
    render::{self, FitTo},
    resvg::tiny_skia::{ColorU8, Pixmap},
};

#[test]
fn png_contains_styled_terminal_and_monospace_text() {
    let mut diagram = Diagram::new(Terminal::new("BEGIN".to_owned()));
    diagram.add_css(
        "g.terminal > rect { fill: #35a46f; }
         g.terminal > text { fill: #db2763; font: 14px monospace; text-anchor: middle; }",
    );

    let png = render::to_png(&diagram.to_string(), &FitTo::MaxWidth(256)).unwrap();
    let pixmap = Pixmap::decode_png(&png).unwrap();

    let terminal_fill = ColorU8::from_rgba(0x35, 0xa4, 0x6f, 255).premultiply();
    let text_fill = ColorU8::from_rgba(0xdb, 0x27, 0x63, 255).premultiply();
    assert!(
        pixmap.pixels().contains(&terminal_fill),
        "missing terminal fill"
    );
    assert!(
        pixmap.pixels().contains(&text_fill),
        "missing monospace text fill (requires an installed monospace font)"
    );
}

#[test]
fn caller_css_overrides_bundled_fill_in_either_order() {
    let css = "svg.railroad rect { fill: #ff8000; }";
    let fill = ColorU8::from_rgba(255, 128, 0, 255).premultiply();

    for custom_first in [true, false] {
        let mut diagram = Diagram::new(Terminal::new("item".to_owned()));
        diagram.set_theme(Theme::DarkRendersafe);
        if custom_first {
            diagram.add_css(css);
            diagram.embed_bundled_css();
        } else {
            diagram.embed_bundled_css();
            diagram.add_css(css);
        }

        let png = render::to_png(&diagram.to_string(), &FitTo::MaxWidth(256)).unwrap();
        let pixmap = Pixmap::decode_png(&png).unwrap();
        assert!(
            pixmap.pixels().contains(&fill),
            "custom first: {custom_first}"
        );
    }
}

#[test]
fn png_contains_embedded_png_image() {
    // The embedded 1x1 PNG contains a single opaque #2468ad pixel.
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
        width="1" height="1">
        <image width="1" height="1"
            xlink:href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQyVgLAAHtAToq8Ev5AAAAAElFTkSuQmCC"/>
    </svg>"#;
    let png = render::to_png(svg, &FitTo::MaxWidth(1)).unwrap();
    let pixmap = Pixmap::decode_png(&png).unwrap();

    let image_fill = ColorU8::from_rgba(0x24, 0x68, 0xad, 255).premultiply();
    assert_eq!(
        pixmap.pixel(0, 0),
        Some(image_fill),
        "missing embedded PNG pixel"
    );
}

#[test]
fn png_fit_uses_fractional_svg_dimensions() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="0.5" height="0.75">
        <rect width="0.5" height="0.75"/>
    </svg>"#;
    for fit in [
        FitTo::MaxWidth(60),
        FitTo::MaxHeight(90),
        FitTo::MaxSize {
            width: 100,
            height: 90,
        },
    ] {
        let png = render::to_png(svg, &fit).unwrap();
        let pixmap = Pixmap::decode_png(&png).unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (60, 90), "{fit:?}");
        assert_eq!(pixmap.pixel(59, 89).unwrap().alpha(), 255, "{fit:?}");
    }
}

#[test]
fn render_api_reports_invalid_xml() {
    assert_eq!(FitTo::from_size(Some(320), None), FitTo::MaxWidth(320));
    assert!(matches!(
        render::to_png("not xml at all <<<", &FitTo::default()),
        Err(render::Error::XMLParse(_))
    ));
}

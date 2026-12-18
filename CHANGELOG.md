# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [unreleased]

## [0.4.1] - 2026-12-18

- Add `Bypass` for optional prefixes, suffixes and contiguous runs through a designated child.

## [0.4.0] - 2026-12-06

- Remove the public `svg::encode_attribute` function
- Introduce `AttributeName`, `AttributeValue` and `HasAttributes` for nodes that accept custom SVG attributes.
- `svg::StartTag::attr` now takes an `AttributeName` and an `AttributeValue`.
- `svg::Element::set` and `set_all` now take validated `AttributeName` and `AttributeValue` pairs.
- `svg::Element::new` now takes a validated `svg::ElementName`. Use `element_name!` for literals and `ElementName::new` for runtime names.
- `svg::Renderer` applies the same element-name validation to start and end tags.
- Escape line breaks in SVG text, attributes, and CSS to support embedding in CommonMark HTML blocks
- Replace XML 1.0 forbidden characters in SVG text with U+FFFD
- Keep the vertical connector and return rail separate in `Stack` when the last row is slightly wider than an earlier row
- Avoid repeated geometry measurements when sizing or drawing nested `LabeledBox` nodes
- Preserve the SVG aspect ratio when fitting PNGs, including for fractional source dimensions
- Fix typo in dark+rendersafe default stylesheet
- Try to pick _some_ monospace font in case fontdb does not advertise one under that name
- Don't panic on internal errors with using `Diagram::write()`
- Add `Diagram::set_theme` and `Diagram::embed_bundled_css` to select a theme
  and embed the shared stylesheet independently.
- Set MSRV (1.88)

### Migrating from 0.3 to 0.4

Update your dependency to `railroad = "0.4"` and use Rust 1.88 or later.

- For custom node attributes, import `railroad::HasAttributes` to bring `attr` into scope.
  Use `attr_name!` and `attr_value!` for literals, and `AttributeName::new` and
  `AttributeValue::new` for runtime strings. Pass values before XML escaping.
  The SVG writer handles escaping, and `svg::encode_attribute` has been removed.

  ```rust
  use railroad::{HasAttributes, Terminal, attr_name, attr_value};

  let mut node = Terminal::new("item".to_owned());
  node.attr(attr_name!("data-label")).or_insert(attr_value!("A & B"));
  ```

- For custom SVG, pass `element_name!("g")` to `svg::Element::new` or validate a
  runtime name with `svg::ElementName::new`. Pass typed attribute pairs to
  `Element::set` and `set_all`.
- Use `Link::try_new` if the URI may contain characters forbidden by XML 1.0.
  `Link::new` now panics on those characters.
- `Stylesheet` is now `Theme`. Load `DEFAULT_CSS` for all bundled themes in place
  of `Stylesheet::stylesheet()` and call `Diagram::set_theme` on each inline
  diagram. For a self-contained SVG, use `Diagram::new_with_stylesheet` or call
  `Diagram::embed_bundled_css` after selecting the theme.
  The bundled CSS now requires a theme class on the diagram. To keep the light
  theme when using `diagram.add_css(DEFAULT_CSS)`, also call
  `diagram.set_theme(Theme::Light)` or replace the `add_css` call with
  `diagram.add_default_css()`.
- For PNG rendering, `render::to_png` keeps its signature. If you use `resvg`
  types from its errors, import them through `railroad::resvg` or update your
  direct `resvg` dependency to 0.50.
- If upgrading from before 0.3.12, `Stack::push`, `Choice::push`, and
  `MultiChoice::push_column` now return `&mut Self`.

## [0.3.12] - 2026-10-31

- Harmonize methods available on built-in `Node`-impls
- `Stack::push`, `Choice::push`, and `MultiChoice::push_column` now return
  `&mut Self` instead of `()`.

## [0.3.11] - 2026-10-22

- Add `Subsequence` to select one or more child nodes while preserving their order
- Fix vertical rail arrowheads pointing the wrong way in right-to-left nodes, including nested `Repeat` return paths

## [0.3.10] - 2026-10-07

- Add `Scale` for uniform scaling
- Add `Alignment`
- Attributes set by built-in Nodes take precedence over custom attributes
- Fix attributes being emitted more than once, breaking XML
- Fix disconnected `MultiChoice` exit routes and insufficient bend clearance for short alternatives
- Fix "arrowheads" on the connecting rails sometimes clipping the advertised bounds of their Nodes
- Add `Annotation` for checkpoints connected to any node, with optional ahead/behind indicators
- Add `ContinuationStart` and `ContinuationEnd` ellipsis markers for diagrams that continue beyond their displayed boundaries
- Add `Continuation` to mark omitted sections within a diagram

## [0.3.9] - 2026-08-15
- Fix `Optional` and `Repeat` padding so arrowheads fit within their advertised geometry
- Add Rust, Coal, Navy, and Ayu [`Stylesheet`] variants
- Bump `resvg` to 0.48

## [0.3.8] - 2026-07-16
- Fix `Stack` connectors overshooting the node's advertised width
- Use `fill-opacity` instead of `rgba()` for broader SVG renderer compatibility

## [0.3.7] - 2026-04-22
- Add the multi-column `MultiChoice` container

## [0.3.6] - 2026-04-12
- Add the direct streaming renderer API through `svg::Renderer` and `Node::render`
- Refactor node implementations into focused submodules
- Add benchmarks and expand API documentation

## [0.3.5] - 2026-04-11
- Improve rendering performance when the `visual-debug` feature is enabled

## [0.3.4] - 2026-04-11
- Add `NodeGeometry` and geometry-aware drawing to avoid repeated layout computation
- Escape user-supplied SVG text and attribute names and values
- Fix the missing `xmlns:railroad` declaration when `visual-debug` is enabled
- Bump `resvg` to 0.47

## [0.3.3] - 2025-06-06
- Switch to Rust edition 2024
- Bump `unicode-width` to 0.2
- Bump `resvg` to 0.45

## [0.3.2] - 2024-07-26
- Add light, dark, and render-safe [`Stylesheet`] variants
- Add optional `resvg` support and `render::to_png`

## [0.3.1] - 2024-07-14
- Add `svg::encode_attribute`

## [0.3.0] - 2024-07-12
- Replace the `htmlescape` dependency with internal escaping

## [0.2.0] - 2023-04-29
- Rename the `RailroadNode` trait to `Node`
- Add `FromIterator` implementations for container nodes
- Switch to stable Rust and edition 2021

## [0.1.1] - 2018-11-03
- Track the horizontal drawing direction so diagrams can render right-to-left arrows
- Make `Link` elements SVG 1.1 compliant and add link-target support

## [0.1.0] - 2018-10-24
- Initial release


[unreleased]: https://github.com/lukaslueg/railroad/compare/0.4.1...master
[0.4.1]: https://github.com/lukaslueg/railroad/compare/0.4.0...0.4.1
[0.4.0]: https://github.com/lukaslueg/railroad/compare/0.3.12...0.4.0
[0.3.12]: https://github.com/lukaslueg/railroad/compare/0.3.11...0.3.12
[0.3.11]: https://github.com/lukaslueg/railroad/compare/0.3.10...0.3.11
[0.3.10]: https://github.com/lukaslueg/railroad/compare/0.3.9...0.3.10
[0.3.9]: https://github.com/lukaslueg/railroad/compare/0.3.8...0.3.9
[0.3.8]: https://github.com/lukaslueg/railroad/compare/0.3.7...0.3.8
[0.3.7]: https://github.com/lukaslueg/railroad/compare/0.3.6...0.3.7
[0.3.6]: https://github.com/lukaslueg/railroad/compare/0.3.5...0.3.6
[0.3.5]: https://github.com/lukaslueg/railroad/compare/0.3.4...0.3.5
[0.3.4]: https://github.com/lukaslueg/railroad/compare/0.3.3...0.3.4
[0.3.3]: https://github.com/lukaslueg/railroad/compare/0.3.2...0.3.3
[0.3.2]: https://github.com/lukaslueg/railroad/compare/80674d2...0.3.2
[0.3.1]: https://github.com/lukaslueg/railroad/compare/0.3.0...80674d2
[0.3.0]: https://github.com/lukaslueg/railroad/compare/0.2.0...0.3.0
[0.2.0]: https://github.com/lukaslueg/railroad/compare/0.1.1...0.2.0
[0.1.1]: https://github.com/lukaslueg/railroad/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/lukaslueg/railroad/releases/tag/0.1.0

[`Stylesheet`]: https://docs.rs/railroad/0.3.12/railroad/enum.Stylesheet.html

### A library to create syntax ("railroad") diagrams as Scalable Vector Graphics (SVG).


[![Build status](https://github.com/lukaslueg/railroad/actions/workflows/check.yml/badge.svg)](https://github.com/lukaslueg/railroad/actions/workflows/check.yml)
[![Crates.io Version](https://img.shields.io/crates/v/railroad.svg)](https://crates.io/crates/railroad)
[![Docs](https://docs.rs/railroad/badge.svg)](https://docs.rs/railroad)

**[Live demo](https://lukaslueg.github.io/macro_railroad_wasm_demo/)** ([code](https://github.com/lukaslueg/macro_railroad_wasm))
**[Some examples](https://htmlpreview.github.io/?https://github.com/lukaslueg/railroad_dsl/blob/master/examples/example_diagrams.html)** using a small [DSL of its own](https://github.com/lukaslueg/railroad_dsl).


Railroad diagrams represent grammar rules as paths from a start point to an end point. Each path describes a sequence accepted by the rule.

Build diagrams by combining nodes such as `Terminal`, `Sequence`, and `Choice`. All built-in nodes are available at the crate root.


```rust
use railroad::*;

let mut seq: Sequence<Box<dyn Node>> = Sequence::default();
seq.push(Box::new(Start))
   .push(Box::new(Terminal::new("BEGIN".to_owned())))
   .push(Box::new(NonTerminal::new("syntax".to_owned())))
   .push(Box::new(End));

let dia = Diagram::new_with_stylesheet(seq, &Theme::Light);
println!("{}", dia);
```

![diagram for create table sql syntax](https://raw.githubusercontent.com/lukaslueg/railroad/master/examples/create_table_stmt.jpeg)

<!-- BEGIN GENERATED VISUAL VOCABULARY -->

## Visual vocabulary

Follow a path from start to end. Read literal tokens along the path, expand named rules, and follow the arrows around branches and loops.

---

**Tokens and control flow**

Tokens, sequences, alternatives, and repetitions.

### Literal token — `Terminal`

Consume exactly the token `if`.

![Consume exactly the token `if`.](examples/vocabulary/terminal.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Terminal::new("if".to_owned());
```

</details>

### Named rule — `NonTerminal`

Expand the named rule `expr`.

![Expand the named rule `expr`.](examples/vocabulary/nonterminal.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = NonTerminal::new("expr".to_owned());
```

</details>

### Ordered sequence — `Sequence`

Consume `(`, an expression, and `)` in order.

![Consume `(`, an expression, and `)` in order.](examples/vocabulary/sequence.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(Terminal::new("(".to_owned())),
    Box::new(NonTerminal::new("expr".to_owned())),
    Box::new(Terminal::new(")".to_owned())),
]);
```

</details>

### Ordered selection — `Subsequence`

A simplified XML Schema-style duration: `PT` followed by one or more hours (`H`), minutes (`M`), and seconds (`S`), in order. Here, `digits` means one or more decimal digits. Accepts `PT1H`, `PT1H3S`, and `PT1H2M3S`; rejects `PT` and `PT3S1H`.

![A simplified XML Schema-style duration: `PT` followed by one or more hours (`H`), minutes (`M`), and seconds (`S`), in order. Here, `digits` means one or more decimal digits. Accepts `PT1H`, `PT1H3S`, and `PT1H2M3S`; rejects `PT` and `PT3S1H`.](examples/vocabulary/subsequence.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(Terminal::new("PT".to_owned())),
    Box::new(Subsequence::new(vec![
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(NonTerminal::new("digits".to_owned())),
            Box::new(Terminal::new("H".to_owned())),
        ]),
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(NonTerminal::new("digits".to_owned())),
            Box::new(Terminal::new("M".to_owned())),
        ]),
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(NonTerminal::new("digits".to_owned())),
            Box::new(Terminal::new("S".to_owned())),
        ]),
    ])),
]);
```

</details>

### Optional contiguous run — `Bypass`

Skip the entire group or include a date. A weekday may precede the date. A time may follow it, and a zone requires a time.

![Skip the entire group or include a date. A weekday may precede the date. A time may follow it, and a zone requires a time.](examples/vocabulary/bypass.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Bypass::new_around(
    vec![NonTerminal::new("weekday".to_owned())],
    NonTerminal::new("date".to_owned()),
    vec![
        NonTerminal::new("time".to_owned()),
        NonTerminal::new("zone".to_owned()),
    ],
);
```

</details>

### Alternatives — `Choice`

Choose exactly one alternative: `true` or `false`.

![Choose exactly one alternative: `true` or `false`.](examples/vocabulary/choice.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Choice::new(vec![
    Terminal::new("true".to_owned()),
    Terminal::new("false".to_owned()),
]);
```

</details>

### Optional element — `Optional`

Consume `else`, or take the upper bypass and consume nothing.

![Consume `else`, or take the upper bypass and consume nothing.](examples/vocabulary/optional.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Optional::new(Terminal::new("else".to_owned()));
```

</details>

### One or more — `Repeat`

Consume one or more items using the lower return path.

![Consume one or more items using the lower return path.](examples/vocabulary/one-or-more.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Repeat::new(NonTerminal::new("item".to_owned()), Empty);
```

</details>

### Zero or more — `Optional` + `Repeat`

Skip all items via the upper bypass, or consume one or more via the lower loop.

![Skip all items via the upper bypass, or consume one or more via the lower loop.](examples/vocabulary/zero-or-more.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Optional::new(Repeat::new(NonTerminal::new("item".to_owned()), Empty));
```

</details>

### Separated list — `Repeat`

Consume one or more comma-separated items, without a leading or trailing comma.

![Consume one or more comma-separated items, without a leading or trailing comma.](examples/vocabulary/separated-list.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Repeat::new(
    NonTerminal::new("item".to_owned()),
    Terminal::new(",".to_owned()),
);
```

</details>

---

**Annotations and assertions**

`Annotation` connects a checkpoint to any node below the path. Use `LabeledBox` to add a border and label. Its marker can point ahead or behind in the reading direction. The examples below use these markers to illustrate lookahead and lookbehind assertions.

### Attach a note — `Annotation`

Connect a checkpoint to a labeled box below the path.

![Connect a checkpoint to a labeled box below the path.](examples/vocabulary/annotation.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Annotation::new(LabeledBox::new(
    NonTerminal::new("statement".to_owned()),
    Comment::new("Only at top level".to_owned()),
));
```

</details>

### Example: negative lookahead — `Annotation::new_ahead`

Consume one ASCII character if the upcoming input does not start with a quote, backslash, or CR. The assertion itself consumes no input.

![Consume one ASCII character if the upcoming input does not start with a quote, backslash, or CR. The assertion itself consumes no input.](examples/vocabulary/negative-lookahead.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(Annotation::new_ahead(LabeledBox::new(
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(Choice::<Box<dyn Node>>::new(vec![
                Box::new(Terminal::new("\"".to_owned())),
                Box::new(Terminal::new("\\".to_owned())),
                Box::new(NonTerminal::new("CR".to_owned())),
            ])),
            Box::new(Continuation)]),
        Comment::new("Must not match ahead".to_owned()),
    ))),
    Box::new(NonTerminal::new("ASCII".to_owned())),
]);
```

</details>

### Example: negative lookbehind — `Annotation::new_behind`

Match a decimal integer, then reject exactly `0`.

![Match a decimal integer, then reject exactly `0`.](examples/vocabulary/negative-lookbehind.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(NonTerminal::new("DECIMAL".to_owned())),
    Box::new(Annotation::new_behind(LabeledBox::new(
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(Continuation),
            Box::new(Terminal::new("0".to_owned())),
        ]),
        Comment::new("Must not match behind".to_owned()),
    ))),
]);
```

</details>

---

**Layout**

Stacks and choices connect their children; grids arrange independent diagrams.

### Continue on another row — `Stack`

Read the same `(`, expression, `)` sequence across connected rows.

![Read the same `(`, expression, `)` sequence across connected rows.](examples/vocabulary/stack.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Stack::<Box<dyn Node>>::new(vec![
    Box::new(Terminal::new("(".to_owned())),
    Box::new(NonTerminal::new("expr".to_owned())),
    Box::new(Terminal::new(")".to_owned())),
]);
```

</details>

### Alternatives in columns — `MultiChoice`

Choose one of four alternatives spread across two columns: `true`, `false`, `null`, or `undefined`.

![Choose one of four alternatives spread across two columns: `true`, `false`, `null`, or `undefined`.](examples/vocabulary/multi-choice.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = MultiChoice::new(vec![
    vec![
        Terminal::new("true".to_owned()),
        Terminal::new("false".to_owned()),
    ],
    vec![
        Terminal::new("null".to_owned()),
        Terminal::new("undefined".to_owned()),
    ],
]);
```

</details>

### Independent rows — `VerticalGrid`

Place independent diagrams above one another, with no connecting path.

![Place independent diagrams above one another, with no connecting path.](examples/vocabulary/vertical-grid.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = VerticalGrid::new(vec![
    Sequence::<Box<dyn Node>>::new(vec![
        Box::new(SimpleStart),
        Box::new(Terminal::new("yes".to_owned())),
        Box::new(SimpleEnd),
    ]),
    Sequence::<Box<dyn Node>>::new(vec![
        Box::new(SimpleStart),
        Box::new(Terminal::new("no".to_owned())),
        Box::new(SimpleEnd),
    ]),
]);
```

</details>

### Independent columns — `HorizontalGrid`

Place the same independent diagrams beside one another.

![Place the same independent diagrams beside one another.](examples/vocabulary/horizontal-grid.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = HorizontalGrid::new(vec![
    Sequence::<Box<dyn Node>>::new(vec![
        Box::new(SimpleStart),
        Box::new(Terminal::new("yes".to_owned())),
        Box::new(SimpleEnd),
    ]),
    Sequence::<Box<dyn Node>>::new(vec![
        Box::new(SimpleStart),
        Box::new(Terminal::new("no".to_owned())),
        Box::new(SimpleEnd),
    ]),
]);
```

</details>

### Shared label column — `Alignment`

Reserve equal widths for rule labels so each diagram body begins at the same horizontal position.

![Reserve equal widths for rule labels so each diagram body begins at the same horizontal position.](examples/vocabulary/aligned-rule-labels.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = {
    let labels = ["expr", "statement", "item"].map(|text| Comment::new(text.to_owned()));
    let column_width = labels.iter().map(Node::width).max().unwrap_or(0);
    let rows = labels.into_iter().map(|label| {
        HorizontalGrid::<Box<dyn Node>>::new(vec![
            Box::new(Alignment::new(
                label,
                column_width,
                0,
                HorizontalAlignment::Start,
                VerticalAlignment::Top,
                false,
            )),
            Box::new(Sequence::<Box<dyn Node>>::new(vec![
                Box::new(SimpleStart),
                Box::new(NonTerminal::new("body".to_owned())),
                Box::new(SimpleEnd),
            ])),
        ])
    });
    rows.collect::<VerticalGrid<_>>()
};
```

</details>

### Vertical alignment — `Alignment`

Place a choice at the top, center, or bottom of equal-height boxes. The choice keeps its natural size, and its connecting rail moves with it.

![Place a choice at the top, center, or bottom of equal-height boxes. The choice keeps its natural size, and its connecting rail moves with it.](examples/vocabulary/alignment.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = {
    let placements = [
        (VerticalAlignment::Top, "Top"),
        (VerticalAlignment::Centered, "Centered"),
        (VerticalAlignment::Bottom, "Bottom"),
    ];
    placements.into_iter().map(|(vertical, label)| {
        Sequence::<Box<dyn Node>>::new(vec![
            Box::new(SimpleStart),
            Box::new(LabeledBox::new(
                Alignment::new(
                    Choice::new(vec![
                        Terminal::new("yes".to_owned()),
                        Terminal::new("no".to_owned()),
                    ]),
                    120,
                    110,
                    HorizontalAlignment::Centered,
                    vertical,
                    true,
                ),
                Comment::new(label.to_owned()),
            )),
            Box::new(SimpleEnd),
        ])
    }).collect::<HorizontalGrid<_>>()
};
```

</details>

### Scale a subtree — `Scale`

Enlarge the inline comment and shrink the return-path comment, keeping their connecting rails aligned.

![Enlarge the inline comment and shrink the return-path comment, keeping their connecting rails aligned.](examples/vocabulary/scale.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Repeat::new(
    Scale::new(Comment::new("Scaled up".to_owned()), 1.5),
    Scale::new(Comment::new("Scaled down".to_owned()), 0.75),
);
```

</details>

---

**Labels, links, and markers**

Add explanatory text, hyperlinks, and start, end, or omission markers.

### Explanatory text — `Comment`

Show explanatory text along the path, without consuming a token.

![Show explanatory text along the path, without consuming a token.](examples/vocabulary/comment.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Comment::new("an expression follows".to_owned());
```

</details>

### Label a group — `LabeledBox`

Draw a box around a node, with a label above it.

![Draw a box around a node, with a label above it.](examples/vocabulary/labeled-box.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = LabeledBox::new(
    NonTerminal::new("expr".to_owned()),
    Comment::new("expression".to_owned()),
);
```

</details>

### Make a node clickable — `Link`

Link a node to documentation. Open the SVG directly or embed it inline to use the link.

![Link a node to documentation. Open the SVG directly or embed it inline to use the link.](examples/vocabulary/link.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Link::new(
    NonTerminal::new("expr".to_owned()),
    "https://docs.rs/railroad/latest/railroad/struct.NonTerminal.html".to_owned(),
);
```

</details>

### Mark the boundaries — `Start` and `End`

Vertical bars mark the beginning and end of a complete diagram.

![Vertical bars mark the beginning and end of a complete diagram.](examples/vocabulary/start-end.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(Start),
    Box::new(NonTerminal::new("expr".to_owned())),
    Box::new(End),
]);
```

</details>

### Compact boundaries — `SimpleStart` and `SimpleEnd`

Circles provide compact start and end markers.

![Circles provide compact start and end markers.](examples/vocabulary/simple-start-end.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(SimpleStart),
    Box::new(NonTerminal::new("expr".to_owned())),
    Box::new(SimpleEnd),
]);
```

</details>

### Show a fragment — `ContinuationStart` and `ContinuationEnd`

Three dots mark omitted portions before and after the fragment.

![Three dots mark omitted portions before and after the fragment.](examples/vocabulary/continuation-start-end.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(ContinuationStart),
    Box::new(NonTerminal::new("expr".to_owned())),
    Box::new(ContinuationEnd),
]);
```

</details>

### Omit a section — `Continuation`

An ellipsis marks an omitted section.

![An ellipsis marks an omitted section.](examples/vocabulary/continuation.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Sequence::<Box<dyn Node>>::new(vec![
    Box::new(Terminal::new("BEGIN".to_owned())),
    Box::new(Continuation),
    Box::new(Terminal::new("END".to_owned())),
]);
```

</details>

### Draw nothing — `Empty`

Use `Empty` where a node is required but no input is consumed. The first alternative contains a label but no token.

![Use `Empty` where a node is required but no input is consumed. The first alternative contains a label but no token.](examples/vocabulary/empty.svg)

<details>
<summary>Rust</summary>

```rust
use railroad::*;

let node = Choice::<Box<dyn Node>>::new(vec![
    Box::new(LabeledBox::new(
        Empty,
        Comment::new("Default".to_owned()),
    )),
    Box::new(Terminal::new("ASC".to_owned())),
    Box::new(Terminal::new("DESC".to_owned())),
]);
```

</details>

<!--
Generated by examples/readme.rs.
Regenerate: cargo run --no-default-features --example readme
Check: cargo run --no-default-features --example readme -- --check
-->
<!-- END GENERATED VISUAL VOCABULARY -->

---

## Implementing [`Node`](https://docs.rs/railroad/latest/railroad/trait.Node.html)

Custom nodes must draw within their reported bounds, with the connecting path at `y + entry_height()`. Leaf nodes need to implement `entry_height()`, `height()`, `width()`, and `draw()`. Composite nodes can override `compute_geometry()`, `draw_with_geometry()`, and `render_with_geometry()` to compute child geometry once and reuse it during rendering.

Use `railroad::svg` to construct SVG elements and paths. See the [crate documentation](https://docs.rs/railroad/latest/railroad/) for the full API.

## Developing nodes

Run `cargo run --example visuals` and open `examples/visuals.html` in a browser. The CI examples artifact includes the same self-contained page. To let a browser agent inspect it over HTTP, run `python3 -m http.server 8000 --bind 127.0.0.1 --directory examples` and use `http://127.0.0.1:8000/visuals.html`.

Choose a section or jump to a case such as `#stack-narrow`. Inspect the rendered diagrams against the caption, including both diagrams in a comparison. Report the case ID, expected and observed behavior, and a screenshot of any failure. Regenerate with `--features visual-debug` to toggle red guides on the page and include geometry metadata in the SVG.

Add checks to the section functions listed in `examples/visuals.rs`. Give each case a stable ID and describe a visible failure or a route to trace. Test API behavior, exact geometry and serialization in Rust.

## Validation

The test suite validates SVG test cases against the W3C SVG 1.1 DTD and the bundled stylesheet with the Nu Html Checker. A validation failure caused by the library's provided nodes, rendering methods, or bundled stylesheet is considered a bug and should be reported as such.

---

## Themes

For self-contained SVGs, use `Diagram::new_with_stylesheet` to select a built-in
[theme](https://docs.rs/railroad/latest/railroad/enum.Theme.html) and embed
the shared stylesheet. On an existing diagram, call `Diagram::embed_bundled_css`
to embed it while preserving the theme you selected.

For inline diagrams, load `railroad::DEFAULT_CSS` once in the embedding page and
select a theme on each diagram. A later call replaces the previous selection.

```rust
use railroad::{Diagram, Theme, Terminal};

let mut diagram = Diagram::new(Terminal::new("item".to_owned()));
diagram.set_theme(Theme::Coal);
```

The root SVG has the classes `railroad railroad-themed railroad-theme-coal`.
Use `railroad-themed` to style all themed diagrams and `railroad-theme-*` classes
to target individual themes. The available suffixes are `light`, `dark`,
`light-safe`, `dark-safe`, `rust`, `coal`, `navy`, and `ayu`.

To switch a group of diagrams in the browser, put them inside an element
with an ID such as `live-examples` and replace each diagram's theme class.

```js
for (const svg of document.querySelectorAll("#live-examples svg.railroad-themed")) {
  const current = [...svg.classList].find(name => name.startsWith("railroad-theme-"));
  if (current) {
    svg.classList.replace(current, "railroad-theme-dark");
  }
}
```

Supply custom CSS from the page or embed it with `Diagram::add_css`.

### Default light
![Default light](examples/theme_light.jpg)

### Default dark
![Default dark](examples/theme_dark.jpg)

### Rust
![Rust](examples/theme_rust.jpg)

### Coal
![Coal](examples/theme_coal.jpg)

### Navy
![Navy](examples/theme_navy.jpg)

### Ayu
![Ayu](examples/theme_ayu.jpg)


---

This library took strong inspiration from Tab Atkins-Bittner's `railroad-diagrams`.

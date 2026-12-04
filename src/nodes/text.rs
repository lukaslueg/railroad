use std::fmt;

use crate::{
    Attributes, HDir, Node, NodeGeometry, RenderBackend, attr_name, attr_value,
    attributes::impl_has_attributes, emit_text_box, render_group_with_geometry, svg, text_width,
};

/// A literal token, drawn as a rectangle with rounded corners.
#[derive(Debug, Clone)]
pub struct Terminal {
    label: String,
    attributes: Attributes,
}

impl_has_attributes!(
    Terminal,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl Terminal {
    /// Construct a `Terminal` with the given visible label.
    ///
    /// The label is XML-escaped when rendered.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let t = Terminal::new("BEGIN".to_owned());
    /// assert!(Diagram::new(t).to_string().contains("BEGIN"));
    /// ```
    #[must_use]
    pub fn new(label: String) -> Self {
        Self {
            label,
            attributes: Attributes::default(),
        }
    }

    /// Emit the terminal box and centered label through the chosen backend.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        emit_text_box(backend, x, y, geo, &self.label, true)
    }
}

impl Node for Terminal {
    fn entry_height(&self) -> i64 {
        11
    }
    fn height(&self) -> i64 {
        self.entry_height() * 2
    }
    fn width(&self) -> i64 {
        i64::try_from(text_width(&self.label)).unwrap() * 8 + 20
    }

    fn draw(&self, x: i64, y: i64, _: HDir) -> svg::Element {
        let r = svg::Element::new("rect")
            .set(attr_name!("x"), x.into())
            .set(attr_name!("y"), y.into())
            .set(attr_name!("height"), self.height().into())
            .set(attr_name!("width"), self.width().into())
            .set(attr_name!("rx"), attr_value!("10"))
            .set(attr_name!("ry"), attr_value!("10"));
        let t = svg::Element::new("text")
            .set(attr_name!("x"), (x + self.width() / 2).into())
            .set(attr_name!("y"), (y + self.entry_height() + 5).into())
            .text(&self.label);
        svg::Element::new("g")
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("terminal"))
            .debug("terminal", x, y, self)
            .add(r)
            .add(t)
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        _h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "terminal",
            "terminal",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, geo),
        )
    }
}

/// A named grammar rule, drawn as a rectangle.
#[derive(Debug, Clone)]
pub struct NonTerminal {
    label: String,
    attributes: Attributes,
}

impl_has_attributes!(
    NonTerminal,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl NonTerminal {
    /// Construct a `NonTerminal` with the given visible label.
    ///
    /// The label is XML-escaped when rendered.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let nt = NonTerminal::new("expression".to_owned());
    /// assert!(Diagram::new(nt).to_string().contains("expression"));
    /// ```
    #[must_use]
    pub fn new(label: String) -> Self {
        Self {
            label,
            attributes: Attributes::default(),
        }
    }

    /// Emit the non-terminal box and centered label through the chosen backend.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        emit_text_box(backend, x, y, geo, &self.label, false)
    }
}

impl Node for NonTerminal {
    fn entry_height(&self) -> i64 {
        11
    }
    fn height(&self) -> i64 {
        self.entry_height() * 2
    }
    fn width(&self) -> i64 {
        i64::try_from(text_width(&self.label)).unwrap() * 8 + 20
    }

    fn draw(&self, x: i64, y: i64, _: HDir) -> svg::Element {
        svg::Element::new("g")
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("nonterminal"))
            .debug("NonTerminal", x, y, self)
            .add(
                svg::Element::new("rect")
                    .set(attr_name!("x"), x.into())
                    .set(attr_name!("y"), y.into())
                    .set(attr_name!("height"), self.height().into())
                    .set(attr_name!("width"), self.width().into()),
            )
            .add(
                svg::Element::new("text")
                    .set(attr_name!("x"), (x + self.width() / 2).into())
                    .set(attr_name!("y"), (y + self.entry_height() + 5).into())
                    .text(&self.label),
            )
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        _h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "nonterminal",
            "NonTerminal",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, geo),
        )
    }
}

/// Explanatory text drawn inline on the connecting path.
///
/// Use as a label for [`crate::LabeledBox`] or as explanatory text
/// within a [`crate::Sequence`].
#[derive(Debug, Clone)]
pub struct Comment {
    text: String,
    attributes: Attributes,
}

impl_has_attributes!(
    Comment,
    attributes,
    "Custom attributes on the `<text>` element."
);

impl Comment {
    /// Construct a `Comment` with the given text.
    ///
    /// The text is XML-escaped when rendered.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let c = Comment::new("/* note */".to_owned());
    /// assert!(Diagram::new(c).to_string().contains("/* note */"));
    /// ```
    #[must_use]
    pub fn new(text: String) -> Self {
        Self {
            text,
            attributes: Attributes::default(),
        }
    }
}

impl Node for Comment {
    fn entry_height(&self) -> i64 {
        10
    }
    fn height(&self) -> i64 {
        20
    }
    fn width(&self) -> i64 {
        i64::try_from(text_width(&self.text)).unwrap() * 7 + 10
    }

    fn draw(&self, x: i64, y: i64, _: HDir) -> svg::Element {
        svg::Element::new("text")
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("comment"))
            .set(attr_name!("x"), (x + self.width() / 2).into())
            .set(attr_name!("y"), (y + 15).into())
            .text(&self.text)
            .debug("Comment", x, y, self)
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        _h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        let mut text = out.start_element("text")?;
        text.attr_hashmap(&self.attributes);
        text.attr(attr_name!("class"), attr_value!("comment"));
        text.attr(attr_name!("x"), (x + geo.width / 2).into());
        text.attr(attr_name!("y"), (y + 15).into());
        crate::add_debug_attrs(&mut text, "Comment", x, y, geo)?;
        text.finish()?;
        out.write_text(&self.text)?;
        out.end_element("text")?;
        crate::write_debug_overlay(out, x, y, geo)
    }
}

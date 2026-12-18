use std::{cmp, fmt, iter};

use crate::{
    ARC_RADIUS, Attributes, HDir, Node, NodeGeometry, RenderBackend, attr_name, attr_value,
    attributes::impl_has_attributes, draw_group_with_geometry, element_name,
    render_group_with_geometry, svg,
};

/// A horizontal group of elements, connected from left to right.
///
/// See [`Stack`] for a connected vertical sequence, or [`Subsequence`] for
/// a sequence whose elements can be skipped individually.
#[derive(Debug, Clone)]
pub struct Sequence<N> {
    children: Vec<N>,
    attributes: Attributes,
}

impl_has_attributes!(
    Sequence<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> Sequence<N> {
    const SPACING: i64 = 10;

    /// Create a `Sequence` from an ordered list of children.
    ///
    /// The children are connected left-to-right with a horizontal path segment
    /// between adjacent elements.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let seq: Sequence<Box<dyn Node>> = Sequence::new(vec![
    ///     Box::new(Start),
    ///     Box::new(End),
    /// ]);
    /// assert!(Diagram::new(seq).to_string().starts_with("<svg"));
    /// ```
    #[must_use]
    pub fn new(children: Vec<N>) -> Self {
        Self {
            children,
            ..Self::default()
        }
    }

    /// Append a child and return `&mut self` for chaining.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let mut seq: Sequence<Box<dyn Node>> = Sequence::default();
    /// seq.push(Box::new(Start)).push(Box::new(End));
    /// ```
    pub fn push(&mut self, child: N) -> &mut Self {
        self.children.push(child);
        self
    }

    /// Unwrap this sequence, returning the children in order.
    #[must_use]
    pub fn into_inner(self) -> Vec<N> {
        self.children
    }

    /// Emit sequence children and their connecting segments in a single shared pass.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        let mut running_x = 0;
        for (child, child_geo) in self.children.iter().zip(geo.children.iter()) {
            backend.push_child(
                child,
                x + running_x,
                y + geo.entry_height - child_geo.entry_height,
                h_dir,
                child_geo,
            )?;
            running_x += child_geo.width + Self::SPACING;
        }

        let mut running_x = x;
        for child_geo in geo.children.iter().rev().skip(1).rev() {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(running_x + child_geo.width, y + geo.entry_height)
                    .horizontal(Self::SPACING),
            )?;
            running_x += child_geo.width + Self::SPACING;
        }
        Ok(())
    }
}

impl<N> Default for Sequence<N> {
    fn default() -> Self {
        Self {
            children: Vec::new(),
            attributes: Attributes::default(),
        }
    }
}

impl<N> iter::FromIterator<N> for Sequence<N> {
    fn from_iter<T: IntoIterator<Item = N>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<N> Node for Sequence<N>
where
    N: Node,
{
    fn entry_height(&self) -> i64 {
        self.children
            .iter()
            .map(Node::entry_height)
            .max()
            .unwrap_or_default()
    }

    fn height(&self) -> i64 {
        self.children
            .iter()
            .map(Node::entry_height)
            .max()
            .unwrap_or_default()
            + self
                .children
                .iter()
                .map(Node::height_below_entry)
                .max()
                .unwrap_or_default()
    }

    fn width(&self) -> i64 {
        let l = self.children.len();
        if l > 1 {
            self.children.iter().map(Node::width).sum::<i64>()
                + (i64::try_from(l).unwrap() - 1) * Self::SPACING
        } else {
            self.children.iter().map(Node::width).sum()
        }
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        let mut g = svg::Element::new(element_name!("g"))
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("sequence"));
        let mut running_x = 0;
        for child in &self.children {
            g.push(child.draw(
                x + running_x,
                y + self.entry_height() - child.entry_height(),
                h_dir,
            ));
            running_x += child.width() + Self::SPACING;
        }

        let mut running_x = x;
        for child in self.children.iter().rev().skip(1).rev() {
            g.push(
                svg::PathData::new(h_dir)
                    .move_to(running_x + child.width(), y + self.entry_height())
                    .horizontal(Self::SPACING)
                    .into_path(),
            );
            running_x += child.width() + Self::SPACING;
        }
        g.debug("Sequence", x, y, self)
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<NodeGeometry> =
            self.children.iter().map(|c| c.compute_geometry()).collect();
        let entry_height = children.iter().map(|g| g.entry_height).max().unwrap_or(0);
        let height_below = children
            .iter()
            .map(|g| g.height_below_entry())
            .max()
            .unwrap_or(0);
        let total_width: i64 = children.iter().map(|g| g.width).sum();
        let l = children.len();
        let width = if l > 1 {
            total_width + (i64::try_from(l).unwrap() - 1) * Self::SPACING
        } else {
            total_width
        };
        NodeGeometry {
            entry_height,
            height: entry_height + height_below,
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(
            &self.attributes,
            "sequence",
            "Sequence",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "sequence",
            "Sequence",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

/// A horizontal sequence with paths through every subsequence of children.
///
/// Children can be skipped individually, but their relative order is preserved
/// and every route traverses at least one child. For `[A, B, C]`, the routes are
/// `A`, `B`, `C`, `AB`, `AC`, `BC`, and `ABC`.
/// See [`Bypass`] for contiguous runs through a designated child.
#[derive(Debug, Clone)]
pub struct Subsequence<N> {
    children: Vec<N>,
    attributes: Attributes,
}

impl_has_attributes!(
    Subsequence<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> Subsequence<N> {
    const SPACING: i64 = 10;

    /// Create a subsequence from children in their traversal order.
    ///
    /// ```rust
    /// use railroad::*;
    ///
    /// let mut seq: Subsequence<Box<dyn Node>> = Subsequence::default();
    /// seq.push(Box::new(Terminal::new("A".to_owned())))
    ///    .push(Box::new(NonTerminal::new("B".to_owned())))
    ///    .push(Box::new(Terminal::new("C".to_owned())));
    /// assert!(Diagram::new(seq).to_string().contains("subsequence"));
    /// ```
    #[must_use]
    pub fn new(children: Vec<N>) -> Self {
        Self {
            children,
            attributes: Attributes::default(),
        }
    }

    /// Append a child and return `&mut self` for chaining.
    pub fn push(&mut self, child: N) -> &mut Self {
        self.children.push(child);
        self
    }

    /// Unwrap this sequence, returning the children in order.
    #[must_use]
    pub fn into_inner(self) -> Vec<N> {
        self.children
    }

    fn routing_width(child: &NodeGeometry) -> i64 {
        cmp::max(child.width, ARC_RADIUS * 2)
    }

    fn bypass_depth(child: &NodeGeometry) -> i64 {
        cmp::max(ARC_RADIUS * 2, child.height_below_entry() + Self::SPACING)
    }

    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        if self.children.len() <= 1 {
            if let Some(child) = self.children.first() {
                backend.push_child(child, x, y, h_dir, &geo.children[0])?;
            }
            return Ok(());
        }

        let radius = ARC_RADIUS;
        let baseline = y + geo.entry_height;
        let upper_y = y + svg::PathData::PADDING;
        // The upper rail skips a prefix. It ends at the last child's entry,
        // rather than providing a route around the entire sequence.
        backend.push_path(
            svg::PathData::new(h_dir)
                .move_to(x, baseline)
                .arc(radius, svg::Arc::WestToNorth)
                .vertical(upper_y - baseline + radius * 2)
                .arc(radius, svg::Arc::SouthToEast),
        )?;

        let mut branch_x = x;
        for (index, (child, child_geo)) in self.children.iter().zip(&geo.children).enumerate() {
            let routing_width = Self::routing_width(child_geo);
            let child_x = branch_x + radius * 2;
            let end_x = child_x + routing_width + if index == 0 { 0 } else { radius * 2 };

            if index + 1 < geo.children.len() {
                // Split at each downward branch so arrowheads are centered
                // between junctions rather than across the entire upper rail.
                let start_x = if index == 0 { child_x } else { branch_x };
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(start_x, upper_y)
                        .horizontal(end_x - start_x),
                )?;
            }

            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(branch_x, baseline)
                    .horizontal(radius * 2),
            )?;
            backend.push_child(
                child,
                child_x,
                baseline - child_geo.entry_height,
                h_dir,
                child_geo,
            )?;
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(child_x + child_geo.width, baseline)
                    .horizontal(end_x - child_x - child_geo.width),
            )?;

            if index > 0 {
                // This joins AFTER the lower bypass branches off. Arriving
                // from the upper rail therefore requires taking this child.
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(branch_x, upper_y)
                        .arc(radius, svg::Arc::WestToSouth)
                        .vertical(baseline - upper_y - radius * 2)
                        .arc(radius, svg::Arc::NorthToEast),
                )?;

                let depth = Self::bypass_depth(child_geo);
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(branch_x, baseline)
                        .arc(radius, svg::Arc::WestToSouth)
                        .vertical(depth - radius * 2)
                        .arc(radius, svg::Arc::NorthToEast)
                        .horizontal(routing_width)
                        .arc(radius, svg::Arc::WestToNorth)
                        .vertical(radius * 2 - depth)
                        .arc(radius, svg::Arc::SouthToEast),
                )?;
            }
            branch_x = end_x;
        }
        Ok(())
    }
}

impl<N> Default for Subsequence<N> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<N> iter::FromIterator<N> for Subsequence<N> {
    fn from_iter<T: IntoIterator<Item = N>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<N: Node> Node for Subsequence<N> {
    fn entry_height(&self) -> i64 {
        self.compute_geometry().entry_height
    }

    fn height(&self) -> i64 {
        self.compute_geometry().height
    }

    fn width(&self) -> i64 {
        self.compute_geometry().width
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        self.draw_with_geometry(x, y, h_dir, &self.compute_geometry())
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<_> = self.children.iter().map(Node::compute_geometry).collect();
        if children.len() <= 1 {
            return NodeGeometry {
                entry_height: children.first().map_or(0, |child| child.entry_height),
                height: children.first().map_or(0, |child| child.height),
                width: children.first().map_or(0, |child| child.width),
                children,
            };
        }

        let entry_height = svg::PathData::PADDING
            + cmp::max(
                ARC_RADIUS * 2,
                children
                    .iter()
                    .map(|child| child.entry_height)
                    .max()
                    .unwrap()
                    + Self::SPACING,
            );
        let height_below = cmp::max(
            children[0].height_below_entry(),
            children
                .iter()
                .skip(1)
                .map(Self::bypass_depth)
                .max()
                .unwrap()
                + svg::PathData::PADDING,
        );
        let width = children.iter().map(Self::routing_width).sum::<i64>()
            + (i64::try_from(children.len()).unwrap() * 4 - 2) * ARC_RADIUS;
        NodeGeometry {
            entry_height,
            height: entry_height + height_below,
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(
            &self.attributes,
            "subsequence",
            "Subsequence",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "subsequence",
            "Subsequence",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

/// A contiguous run of children containing a designated core, or an empty route.
///
/// In left-to-right order, a route can take any suffix of the leading children,
/// traverse the core, then take any prefix of the trailing children. A single
/// upper rail also allows skipping the entire group. Each child is one step,
/// even if it is itself a [`Sequence`] or can match empty input.
///
/// For `A, B, C` with core `B`, the routes are empty, `B`, `AB`, `BC`, and `ABC`.
/// Unlike [`Subsequence`], this cannot select `AC`. With only the core, the
/// routes are the same as [`Optional`](crate::Optional).
#[derive(Debug, Clone)]
pub struct Bypass<N> {
    children: Vec<N>,
    core: usize,
    attributes: Attributes,
}

impl_has_attributes!(
    Bypass<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> Bypass<N> {
    /// Place the leading children, core and trailing children in display order.
    ///
    /// Here the entire date can be omitted. A zone requires a time, and
    /// everything else requires a date.
    ///
    /// ```
    /// use railroad::{Bypass, NonTerminal};
    ///
    /// let rule = |name: &str| NonTerminal::new(name.to_owned());
    /// let date = Bypass::new_around(
    ///     vec![rule("weekday")],
    ///     rule("date"),
    ///     vec![rule("time"), rule("zone")],
    /// );
    /// ```
    #[must_use]
    pub fn new_around(mut leading: Vec<N>, core: N, trailing: Vec<N>) -> Self {
        let index = leading.len();
        leading.reserve(1 + trailing.len());
        leading.push(core);
        leading.extend(trailing);
        Self {
            children: leading,
            core: index,
            attributes: Attributes::default(),
        }
    }

    /// Allow any prefix, including the empty one. For `A, B, C` the nonempty
    /// routes are `A`, `AB` and `ABC`.
    #[must_use]
    pub fn new_prefix(first: N, rest: Vec<N>) -> Self {
        Self::new_around(Vec::new(), first, rest)
    }

    /// Allow any suffix, including the empty one. For `A, B, C` the nonempty
    /// routes are `C`, `BC` and `ABC`.
    #[must_use]
    pub fn new_suffix(before: Vec<N>, last: N) -> Self {
        Self::new_around(before, last, Vec::new())
    }

    /// Recover the arguments to [`Self::new_around`] in display order.
    #[must_use]
    pub fn into_parts(mut self) -> (Vec<N>, N, Vec<N>) {
        let trailing = self.children.split_off(self.core + 1);
        let core = self.children.pop().unwrap();
        (self.children, core, trailing)
    }

    // Each gap fits two quarter turns between the baseline and the upper rail.
    const GAP: i64 = 2 * ARC_RADIUS;

    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        let baseline = y + geo.entry_height;
        let upper = y + svg::PathData::PADDING;
        let vertical = baseline - upper - Self::GAP;
        let mut path = svg::PathData::new(h_dir)
            .move_to(x, baseline)
            .horizontal(Self::GAP)
            .move_to(x, baseline)
            .arc(ARC_RADIUS, svg::Arc::WestToNorth)
            .vertical(-vertical)
            .arc(ARC_RADIUS, svg::Arc::SouthToEast);

        // As in Optional, only the child's own width determines whether
        // an arrow appears and where it is centered.
        for (i, child_geo) in geo.children.iter().enumerate() {
            if i > 0 {
                path = path.horizontal(Self::GAP);
            }
            path = path.horizontal(child_geo.width);
        }

        let mut child_x = x + Self::GAP;
        for (i, (child, child_geo)) in self.children.iter().zip(&geo.children).enumerate() {
            backend.push_child(
                child,
                child_x,
                baseline - child_geo.entry_height,
                h_dir,
                child_geo,
            )?;
            let end = child_x + child_geo.width;
            path = path.move_to(end, baseline).horizontal(Self::GAP);

            // Before the core we can enter the run, after it we can only
            // leave. The final descent rejoins the baseline past all children.
            path = if i < self.core || i + 1 == self.children.len() {
                path.move_to(end, upper)
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                    .vertical(vertical)
                    .arc(ARC_RADIUS, svg::Arc::NorthToEast)
            } else {
                path.move_to(end, baseline)
                    .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                    .vertical(-vertical)
                    .arc(ARC_RADIUS, svg::Arc::SouthToEast)
            };
            child_x = end + Self::GAP;
        }
        backend.push_path(path)
    }
}

impl<N: Node> Node for Bypass<N> {
    fn entry_height(&self) -> i64 {
        self.compute_geometry().entry_height
    }

    fn height(&self) -> i64 {
        self.compute_geometry().height
    }

    fn width(&self) -> i64 {
        self.compute_geometry().width
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        self.draw_with_geometry(x, y, h_dir, &self.compute_geometry())
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<_> = self.children.iter().map(Node::compute_geometry).collect();
        let mut above = ARC_RADIUS;
        let mut below = 0;
        let mut width = Self::GAP;
        for child in &children {
            above = above.max(child.entry_height);
            below = below.max(child.height_below_entry());
            width += child.width + Self::GAP;
        }
        let entry_height = svg::PathData::PADDING + ARC_RADIUS + above;
        NodeGeometry {
            entry_height,
            height: entry_height + below,
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(&self.attributes, "bypass", "Bypass", x, y, geo, |backend| {
            self.emit_with_geometry(backend, x, y, h_dir, geo)
        })
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "bypass",
            "Bypass",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

/// A vertical group of elements, drawn from top to bottom.
///
/// See [`Sequence`] for a connected horizontal sequence.
#[derive(Debug, Clone)]
pub struct Stack<N> {
    children: Vec<N>,
    attributes: Attributes,
}

impl_has_attributes!(
    Stack<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> Stack<N> {
    const SPACING: i64 = 10;
    const PADDING: i64 = ARC_RADIUS * 2;

    /// Create a `Stack` from an ordered list of children.
    ///
    /// Children are connected top-to-bottom: the path exits the right side of
    /// each child, curves down, and re-enters from the left for the next child.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let stack = Stack::new(vec![
    ///     Terminal::new("line 1".to_owned()),
    ///     Terminal::new("line 2".to_owned()),
    /// ]);
    /// assert!(Diagram::new(stack).to_string().starts_with("<svg"));
    /// ```
    #[must_use]
    pub fn new(children: Vec<N>) -> Self {
        Self {
            children,
            ..Self::default()
        }
    }

    /// Append a child to this stack.
    pub fn push(&mut self, child: N) -> &mut Self {
        self.children.push(child);
        self
    }

    /// Unwrap this stack, returning the children in order.
    #[must_use]
    pub fn into_inner(self) -> Vec<N> {
        self.children
    }

    /// Emit the stack connectors and children once for both render backends.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        let left_p = self.left_padding();
        backend.push_path(
            svg::PathData::new(h_dir)
                .move_to(x, y + geo.entry_height)
                .horizontal(left_p),
        )?;

        let mut running_y = y;
        let n = self.children.len();
        for i in 0..n.saturating_sub(1) {
            let child = &self.children[i];
            let child_geo = &geo.children[i];
            let next_geo = &geo.children[i + 1];
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(
                        x + left_p + child_geo.width,
                        running_y + child_geo.entry_height,
                    )
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                    .vertical(cmp::max(
                        0,
                        child_geo.height_below_entry() + Self::SPACING - ARC_RADIUS * 2,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::NorthToWest)
                    .horizontal(-child_geo.width)
                    .arc(ARC_RADIUS, svg::Arc::EastToSouth)
                    .vertical(cmp::max(0, next_geo.entry_height - ARC_RADIUS))
                    .vertical(cmp::max(
                        0,
                        (Self::SPACING - ARC_RADIUS * 2) / 2 + (Self::SPACING - ARC_RADIUS * 2) % 2,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::NorthToEast),
            )?;
            backend.push_child(child, x + left_p, running_y, h_dir, child_geo)?;
            let ph = child_geo.entry_height
                + cmp::max(
                    child_geo.height_below_entry() + Self::SPACING,
                    ARC_RADIUS * 2,
                )
                + ARC_RADIUS
                + cmp::max(0, ARC_RADIUS - next_geo.entry_height);
            running_y += ph;
        }

        if let Some(last_child) = self.children.last() {
            let last_geo = geo.children.last().unwrap();
            if self.children.len() > 1 {
                let rail_y = running_y - y + last_geo.entry_height;
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(
                            x + left_p + last_geo.width,
                            running_y + last_geo.entry_height,
                        )
                        .horizontal_with_clearance(
                            geo.width - last_geo.width - left_p - ARC_RADIUS * 2,
                            rail_y,
                            geo.height - rail_y,
                        )
                        .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                        .vertical(
                            -geo.height
                                + last_geo.height_below_entry()
                                + ARC_RADIUS * 2
                                + geo.entry_height,
                        )
                        .arc(ARC_RADIUS, svg::Arc::SouthToEast),
                )?;
            }
            backend.push_child(last_child, x + left_p, running_y, h_dir, last_geo)?;
        }
        Ok(())
    }

    fn padded_height(&self, child: &dyn Node, next_child: &dyn Node) -> i64 {
        child.entry_height()
            + cmp::max(child.height_below_entry() + Self::SPACING, ARC_RADIUS * 2)
            + ARC_RADIUS
            + cmp::max(0, ARC_RADIUS - next_child.entry_height())
    }

    fn left_padding(&self) -> i64 {
        if self.children.len() > 1 {
            Self::PADDING
        } else {
            0
        }
    }

    fn width_for_rows(mut row_widths: impl DoubleEndedIterator<Item = i64>) -> i64 {
        let last_width = row_widths.next_back().unwrap_or(0);
        let Some(widest_earlier_row) = row_widths.max() else {
            return last_width;
        };

        // Leave room for both arrowheads between the vertical rails.
        // Keep the radius-wide gap when the widest row is among the earlier rows.
        let arrowhead_clearance = 2 * svg::PathData::PADDING;
        let clearance = if widest_earlier_row >= last_width {
            ARC_RADIUS.max(arrowhead_clearance)
        } else {
            arrowhead_clearance
        };
        2 * Self::PADDING + last_width.max(widest_earlier_row + clearance)
    }
}

impl<N> Default for Stack<N> {
    fn default() -> Self {
        Self {
            children: Vec::default(),
            attributes: Attributes::default(),
        }
    }
}

impl<N> iter::FromIterator<N> for Stack<N> {
    fn from_iter<T: IntoIterator<Item = N>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<N> Node for Stack<N>
where
    N: Node,
{
    fn entry_height(&self) -> i64 {
        self.children.first().map(Node::entry_height).unwrap_or(0)
    }

    fn height(&self) -> i64 {
        self.children
            .windows(2)
            .map(|w| self.padded_height(&w[0], &w[1]))
            .sum::<i64>()
            + self.children.last().map(Node::height).unwrap_or(0)
    }

    fn width(&self) -> i64 {
        Self::width_for_rows(self.children.iter().map(Node::width))
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        let left_p = self.left_padding();
        let mut g = svg::Element::new(element_name!("g"))
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("stack"))
            .add(
                svg::PathData::new(h_dir)
                    .move_to(x, y + self.entry_height())
                    .horizontal(left_p)
                    .into_path(),
            );

        let mut running_y = y;
        let n = self.children.len();
        for i in 0..n.saturating_sub(1) {
            let child = &self.children[i];
            let next_child = &self.children[i + 1];
            g.push(
                svg::PathData::new(h_dir)
                    .move_to(x + left_p + child.width(), running_y + child.entry_height())
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                    .vertical(cmp::max(
                        0,
                        child.height_below_entry() + Self::SPACING - ARC_RADIUS * 2,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::NorthToWest)
                    .horizontal(-child.width())
                    .arc(ARC_RADIUS, svg::Arc::EastToSouth)
                    .vertical(cmp::max(0, next_child.entry_height() - ARC_RADIUS))
                    .vertical(cmp::max(
                        0,
                        (Self::SPACING - ARC_RADIUS * 2) / 2 + (Self::SPACING - ARC_RADIUS * 2) % 2,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::NorthToEast)
                    .into_path(),
            );
            g.push(child.draw(x + left_p, running_y, h_dir));
            running_y += self.padded_height(child, next_child);
        }

        if let Some(last_child) = self.children.last() {
            if self.children.len() > 1 {
                let rail_y = running_y - y + last_child.entry_height();
                g.push(
                    svg::PathData::new(h_dir)
                        .move_to(
                            x + left_p + last_child.width(),
                            running_y + last_child.entry_height(),
                        )
                        .horizontal_with_clearance(
                            self.width() - last_child.width() - left_p - ARC_RADIUS * 2,
                            rail_y,
                            self.height() - rail_y,
                        )
                        .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                        .vertical(
                            -self.height()
                                + last_child.height_below_entry()
                                + ARC_RADIUS * 2
                                + self.entry_height(),
                        )
                        .arc(ARC_RADIUS, svg::Arc::SouthToEast)
                        .into_path(),
                );
            }
            g.push(last_child.draw(x + left_p, running_y, h_dir));
        }

        g.debug("Stack", x, y, self)
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<NodeGeometry> =
            self.children.iter().map(|c| c.compute_geometry()).collect();
        let entry_height = children.first().map(|g| g.entry_height).unwrap_or(0);
        let width = Self::width_for_rows(children.iter().map(|g| g.width));
        let height = children
            .windows(2)
            .map(|w| {
                let (cg, ng) = (&w[0], &w[1]);
                cg.entry_height
                    + cmp::max(cg.height_below_entry() + Self::SPACING, ARC_RADIUS * 2)
                    + ARC_RADIUS
                    + cmp::max(0, ARC_RADIUS - ng.entry_height)
            })
            .sum::<i64>()
            + children.last().map(|g| g.height).unwrap_or(0);
        NodeGeometry {
            entry_height,
            height,
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(&self.attributes, "stack", "Stack", x, y, geo, |backend| {
            self.emit_with_geometry(backend, x, y, h_dir, geo)
        })
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "stack",
            "Stack",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

/// Alternatives arranged vertically, with a path through each alternative.
///
/// Include [`crate::Empty`] as an alternative to allow an empty match.
#[derive(Debug, Clone)]
pub struct Choice<N> {
    children: Vec<N>,
    attributes: Attributes,
}

impl_has_attributes!(
    Choice<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> Choice<N> {
    const SPACING: i64 = 10;

    /// Create a `Choice` from an ordered list of alternatives.
    ///
    /// The first child is drawn inline (on the main path); additional children
    /// are drawn below, reachable via downward arcs.
    ///
    /// # Example
    /// ```rust
    /// use railroad::*;
    ///
    /// let choice = Choice::new(vec![
    ///     Terminal::new("A".to_owned()),
    ///     Terminal::new("B".to_owned()),
    /// ]);
    /// assert!(Diagram::new(choice).to_string().starts_with("<svg"));
    /// ```
    #[must_use]
    pub fn new(children: Vec<N>) -> Self {
        Self {
            children,
            ..Self::default()
        }
    }

    /// Append an alternative child.
    pub fn push(&mut self, child: N) -> &mut Self {
        self.children.push(child);
        self
    }

    /// Unwrap this choice, returning the children in order.
    #[must_use]
    pub fn into_inner(self) -> Vec<N> {
        self.children
    }

    fn inner_padding(&self) -> i64 {
        if self.children.len() > 1 {
            ARC_RADIUS * 2
        } else {
            0
        }
    }

    fn padded_height(&self, child: &dyn Node) -> i64 {
        cmp::max(ARC_RADIUS, child.entry_height()) + child.height_below_entry() + Self::SPACING
    }

    /// Emit all choice branches and their connecting arcs through the shared backend.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        let inner_padding = self.inner_padding();
        let max_child_width = geo.children.iter().map(|g| g.width).max().unwrap_or(0);

        backend.push_path(
            svg::PathData::new(h_dir)
                .move_to(x, y + geo.entry_height)
                .horizontal(inner_padding)
                .move_rel(geo.children.first().map(|g| g.width).unwrap_or(0), 0)
                .horizontal_with_clearance(
                    geo.width - inner_padding - geo.children.first().map(|g| g.width).unwrap_or(0),
                    geo.entry_height,
                    geo.height_below_entry(),
                ),
        )?;

        if let Some((first_child, first_child_geo)) =
            self.children.first().zip(geo.children.first())
        {
            backend.push_child(first_child, x + inner_padding, y, h_dir, first_child_geo)?;
        }

        if self.children.len() > 1 {
            let first_geo = &geo.children[0];
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(x, y + geo.entry_height)
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                    .vertical(cmp::max(
                        0,
                        first_geo.height_below_entry() + Self::SPACING - ARC_RADIUS,
                    ))
                    .move_rel(geo.width - ARC_RADIUS * 2, 0)
                    .vertical(-cmp::max(
                        0,
                        first_geo.height_below_entry() + Self::SPACING - ARC_RADIUS,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::SouthToEast),
            )?;

            let base_y = y
                + geo.entry_height
                + cmp::max(ARC_RADIUS, Self::SPACING + first_geo.height_below_entry());
            let mut running_y = base_y;
            for child_geo in geo.children.iter().skip(1).rev().skip(1).rev() {
                let padded = cmp::max(ARC_RADIUS, child_geo.entry_height)
                    + child_geo.height_below_entry()
                    + Self::SPACING;
                let zz = cmp::max(0, child_geo.entry_height - ARC_RADIUS);
                let z = padded - zz;
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(x + ARC_RADIUS, running_y + zz)
                        .vertical(z)
                        .move_rel(geo.width - ARC_RADIUS * 2, 0)
                        .vertical(-z),
                )?;
                running_y += z + zz;
            }

            let mut running_y = base_y;
            for (child, child_geo) in self
                .children
                .iter()
                .skip(1)
                .zip(geo.children.iter().skip(1))
            {
                let rail_y = running_y - y + cmp::max(ARC_RADIUS, child_geo.entry_height);
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(x + ARC_RADIUS, running_y)
                        .vertical(cmp::max(0, child_geo.entry_height - ARC_RADIUS))
                        .arc(ARC_RADIUS, svg::Arc::NorthToEast)
                        .move_rel(child_geo.width, 0)
                        .horizontal_with_clearance(
                            max_child_width - child_geo.width,
                            rail_y,
                            geo.height - rail_y,
                        )
                        .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                        .vertical(-cmp::max(0, child_geo.entry_height - ARC_RADIUS)),
                )?;
                backend.push_child(
                    child,
                    x + ARC_RADIUS * 2,
                    running_y + cmp::max(0, ARC_RADIUS - child_geo.entry_height),
                    h_dir,
                    child_geo,
                )?;
                running_y += cmp::max(ARC_RADIUS, child_geo.entry_height)
                    + child_geo.height_below_entry()
                    + Self::SPACING;
            }
        }
        Ok(())
    }
}

impl<N> iter::FromIterator<N> for Choice<N> {
    fn from_iter<T: IntoIterator<Item = N>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<N> Default for Choice<N> {
    fn default() -> Self {
        Self {
            children: Vec::default(),
            attributes: Attributes::default(),
        }
    }
}

impl<N> Node for Choice<N>
where
    N: Node,
{
    fn entry_height(&self) -> i64 {
        self.children
            .first()
            .map(Node::entry_height)
            .unwrap_or_default()
    }

    fn height(&self) -> i64 {
        if self.children.is_empty() {
            0
        } else if self.children.len() == 1 {
            self.children.iter().map(Node::height).sum()
        } else {
            self.entry_height()
                + cmp::max(
                    ARC_RADIUS,
                    Self::SPACING + self.children[0].height_below_entry(),
                )
                + self
                    .children
                    .iter()
                    .skip(1)
                    .map(|c| self.padded_height(c))
                    .sum::<i64>()
                - Self::SPACING
        }
    }

    fn width(&self) -> i64 {
        if self.children.len() > 1 {
            self.inner_padding()
                + self.children.iter().map(Node::width).max().unwrap_or(0)
                + self.inner_padding()
        } else {
            self.children.iter().map(Node::width).max().unwrap_or(0)
        }
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        let mut g = svg::Element::new(element_name!("g"))
            .extend_attributes(&self.attributes)
            .set(attr_name!("class"), attr_value!("choice"));

        g.push(
            svg::PathData::new(h_dir)
                .move_to(x, y + self.entry_height())
                .horizontal(self.inner_padding())
                .move_rel(
                    self.children.first().map(Node::width).unwrap_or_default(),
                    0,
                )
                .horizontal_with_clearance(
                    self.width()
                        - self.inner_padding()
                        - self.children.first().map(Node::width).unwrap_or_default(),
                    self.entry_height(),
                    self.height_below_entry(),
                )
                .into_path(),
        );

        if let Some(child) = self.children.first() {
            g.push(child.draw(x + self.inner_padding(), y, h_dir));
        }

        if self.children.len() > 1 {
            g.push(
                svg::PathData::new(h_dir)
                    .move_to(x, y + self.entry_height())
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                    .vertical(cmp::max(
                        0,
                        self.children[0].height_below_entry() + Self::SPACING - ARC_RADIUS,
                    ))
                    .move_rel(self.width() - ARC_RADIUS * 2, 0)
                    .vertical(-cmp::max(
                        0,
                        self.children[0].height_below_entry() + Self::SPACING - ARC_RADIUS,
                    ))
                    .arc(ARC_RADIUS, svg::Arc::SouthToEast)
                    .into_path(),
            );

            let mut running_y = y
                + self.entry_height()
                + cmp::max(
                    ARC_RADIUS,
                    Self::SPACING + self.children[0].height_below_entry(),
                );
            for child in self.children.iter().skip(1).rev().skip(1).rev() {
                let z = self.padded_height(child);
                let zz = cmp::max(0, child.entry_height() - ARC_RADIUS);
                let z = z - zz;
                g.push(
                    svg::PathData::new(h_dir)
                        .move_to(x + ARC_RADIUS, running_y + zz)
                        .vertical(z)
                        .move_rel(self.width() - ARC_RADIUS * 2, 0)
                        .vertical(-z)
                        .into_path(),
                );
                running_y += z + zz;
            }

            let mut running_y = y
                + self.entry_height()
                + cmp::max(
                    ARC_RADIUS,
                    Self::SPACING + self.children[0].height_below_entry(),
                );
            for child in self.children.iter().skip(1) {
                let rail_y = running_y - y + cmp::max(ARC_RADIUS, child.entry_height());
                g.push(
                    svg::PathData::new(h_dir)
                        .move_to(x + ARC_RADIUS, running_y)
                        .vertical(cmp::max(0, child.entry_height() - ARC_RADIUS))
                        .arc(ARC_RADIUS, svg::Arc::NorthToEast)
                        .move_rel(child.width(), 0)
                        .horizontal_with_clearance(
                            self.children.iter().map(Node::width).max().unwrap_or(0)
                                - child.width(),
                            rail_y,
                            self.height() - rail_y,
                        )
                        .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                        .vertical(-cmp::max(0, child.entry_height() - ARC_RADIUS))
                        .into_path(),
                );
                g.push(child.draw(
                    x + ARC_RADIUS * 2,
                    running_y + cmp::max(0, ARC_RADIUS - child.entry_height()),
                    h_dir,
                ));
                running_y += self.padded_height(child);
            }
        }

        g.debug("Choice", x, y, self)
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<NodeGeometry> =
            self.children.iter().map(|c| c.compute_geometry()).collect();
        let entry_height = children.first().map(|g| g.entry_height).unwrap_or(0);
        let inner_padding = self.inner_padding();
        let max_width = children.iter().map(|g| g.width).max().unwrap_or(0);
        let width = if children.len() > 1 {
            inner_padding + max_width + inner_padding
        } else {
            max_width
        };
        let height = if children.is_empty() {
            0
        } else if children.len() == 1 {
            children.iter().map(|g| g.height).sum()
        } else {
            let first = &children[0];
            entry_height
                + cmp::max(ARC_RADIUS, Self::SPACING + first.height_below_entry())
                + children
                    .iter()
                    .skip(1)
                    .map(|g| {
                        cmp::max(ARC_RADIUS, g.entry_height)
                            + g.height_below_entry()
                            + Self::SPACING
                    })
                    .sum::<i64>()
                - Self::SPACING
        };
        NodeGeometry {
            entry_height,
            height,
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(&self.attributes, "choice", "Choice", x, y, geo, |backend| {
            self.emit_with_geometry(backend, x, y, h_dir, geo)
        })
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "choice",
            "Choice",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

#[derive(Debug, Clone)]
struct MultiChoiceColumnLayout {
    flat_start: usize,
    flat_end: usize,
    x_offset: i64,
    y_offset: i64,
    width: i64,
    height: i64,
    entry_height: i64,
    max_child_width: i64,
    child_y_offsets: Vec<i64>,
}

#[derive(Debug, Clone)]
struct MultiChoiceLayout {
    columns: Vec<MultiChoiceColumnLayout>,
    top_padding: i64,
    exit_gutter: i64,
}

/// Alternatives arranged in columns, with a path through each alternative.
///
/// Each inner vector is one vertical column of alternatives. Use [`Choice`]
/// for a single column.
#[derive(Debug, Clone)]
pub struct MultiChoice<N> {
    columns: Vec<Vec<N>>,
    attributes: Attributes,
}

impl_has_attributes!(
    MultiChoice<N>,
    attributes,
    "Custom attributes on the outer `<g>` element."
);

impl<N> MultiChoice<N> {
    const SPACING: i64 = 10;
    const COLUMN_SPACING: i64 = ARC_RADIUS;

    /// Create a `MultiChoice` from ordered columns of alternatives.
    ///
    /// Empty columns are ignored for layout. With zero or one non-empty column,
    /// the dimensions match those of [`Choice`].
    #[must_use]
    pub fn new(columns: Vec<Vec<N>>) -> Self {
        Self {
            columns,
            ..Self::default()
        }
    }

    /// Append a column of alternatives.
    pub fn push_column(&mut self, column: Vec<N>) -> &mut Self {
        self.columns.push(column);
        self
    }

    /// Unwrap this multi-choice, returning the columns in order.
    #[must_use]
    pub fn into_inner(self) -> Vec<Vec<N>> {
        self.columns
    }

    fn active_column_count(&self) -> usize {
        self.columns.iter().filter(|c| !c.is_empty()).count()
    }

    fn choice_inner_padding(child_count: usize) -> i64 {
        if child_count > 1 { ARC_RADIUS * 2 } else { 0 }
    }

    fn choice_column_height(children: &[NodeGeometry], spacing: i64) -> i64 {
        if children.is_empty() {
            0
        } else if children.len() == 1 {
            children[0].height
        } else {
            let first = &children[0];
            first.entry_height
                + cmp::max(ARC_RADIUS, spacing + first.height_below_entry())
                + children
                    .iter()
                    .skip(1)
                    .map(|g| {
                        cmp::max(ARC_RADIUS, g.entry_height) + g.height_below_entry() + spacing
                    })
                    .sum::<i64>()
                - spacing
        }
    }

    fn choice_child_y_offsets(children: &[NodeGeometry], spacing: i64) -> Vec<i64> {
        if children.is_empty() {
            Vec::new()
        } else if children.len() == 1 {
            vec![0]
        } else {
            let mut offsets = Vec::with_capacity(children.len());
            offsets.push(0);
            let first = &children[0];
            let mut running_y =
                first.entry_height + cmp::max(ARC_RADIUS, spacing + first.height_below_entry());
            for child in children.iter().skip(1) {
                offsets.push(running_y + cmp::max(0, ARC_RADIUS - child.entry_height));
                running_y +=
                    cmp::max(ARC_RADIUS, child.entry_height) + child.height_below_entry() + spacing;
            }
            offsets
        }
    }

    fn build_layout(&self, child_geometries: &[NodeGeometry]) -> MultiChoiceLayout {
        let active_count = self.active_column_count();
        let mut top_padding = if active_count > 1 { ARC_RADIUS * 2 } else { 0 };
        let exit_gutter = if active_count > 1 { ARC_RADIUS } else { 0 };
        let mut flat_start = 0;
        let mut x_offset = 0;
        let mut columns = Vec::with_capacity(active_count);

        for column in &self.columns {
            let flat_end = flat_start + column.len();
            let column_geometries = &child_geometries[flat_start..flat_end];
            if !column_geometries.is_empty() {
                let max_child_width = column_geometries.iter().map(|g| g.width).max().unwrap_or(0);
                let width = if active_count > 1 {
                    ARC_RADIUS * 2 + max_child_width + ARC_RADIUS
                } else {
                    let inner_padding = Self::choice_inner_padding(column_geometries.len());
                    inner_padding + max_child_width + inner_padding
                };
                let height = Self::choice_column_height(column_geometries, Self::SPACING);
                let entry_height = column_geometries[0].entry_height;
                let child_y_offsets =
                    Self::choice_child_y_offsets(column_geometries, Self::SPACING);
                columns.push(MultiChoiceColumnLayout {
                    flat_start,
                    flat_end,
                    x_offset,
                    y_offset: top_padding,
                    width,
                    height,
                    entry_height,
                    max_child_width,
                    child_y_offsets,
                });
                x_offset += width + Self::COLUMN_SPACING;
            }
            flat_start = flat_end;
        }

        if columns.len() > 1 {
            let top_entry_clearance = cmp::max(0, ARC_RADIUS - columns[0].entry_height);
            if top_entry_clearance > 0 {
                top_padding += top_entry_clearance;
                for column in &mut columns {
                    column.y_offset += top_entry_clearance;
                }
            }

            let node_entry_y = top_padding + columns[0].entry_height;
            for column in columns.iter_mut().skip(1) {
                let column_entry_y = column.y_offset + column.entry_height;
                let entry_gap = column_entry_y - node_entry_y;
                if entry_gap != 0 && entry_gap < ARC_RADIUS * 2 {
                    column.y_offset += ARC_RADIUS * 2 - entry_gap;
                }
            }
        }

        MultiChoiceLayout {
            columns,
            top_padding,
            exit_gutter,
        }
    }

    fn emit_sectioned_vertical<B: RenderBackend>(
        backend: &mut B,
        h_dir: HDir,
        x: i64,
        start_y: i64,
        section_ends: &[i64],
        final_y: i64,
    ) -> fmt::Result {
        let mut running_y = start_y;
        for section_end in section_ends {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(x, running_y)
                    .vertical(section_end - running_y),
            )?;
            running_y = *section_end;
        }
        if final_y > running_y {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(x, running_y)
                    .vertical(final_y - running_y),
            )?;
        }
        Ok(())
    }

    fn emit_sectioned_horizontal<B: RenderBackend>(
        backend: &mut B,
        h_dir: HDir,
        y: i64,
        start_x: i64,
        section_ends: &[i64],
        final_x: i64,
    ) -> fmt::Result {
        let mut running_x = start_x;
        for section_end in section_ends {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(running_x, y)
                    .horizontal(section_end - running_x),
            )?;
            running_x = *section_end;
        }
        backend.push_path(
            svg::PathData::new(h_dir)
                .move_to(running_x, y)
                .horizontal(final_x - running_x),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_incoming_column_spine<B: RenderBackend>(
        backend: &mut B,
        h_dir: HDir,
        column_x: i64,
        branch_x: i64,
        column_entry_y: i64,
        row_branch_ys: &[i64],
        spine_bottom_y: i64,
        is_first_active_column: bool,
    ) -> fmt::Result {
        if is_first_active_column {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(column_x, column_entry_y)
                    .arc(ARC_RADIUS, svg::Arc::WestToSouth),
            )?;
            Self::emit_sectioned_vertical(
                backend,
                h_dir,
                branch_x,
                column_entry_y + ARC_RADIUS,
                row_branch_ys,
                spine_bottom_y,
            )
        } else {
            Self::emit_sectioned_vertical(
                backend,
                h_dir,
                branch_x,
                column_entry_y - ARC_RADIUS,
                row_branch_ys,
                spine_bottom_y,
            )
        }
    }

    /// Emit all branches and their connecting routes through the shared backend.
    fn emit_with_geometry<B: RenderBackend>(
        &self,
        backend: &mut B,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result
    where
        N: Node,
    {
        let layout = self.build_layout(&geo.children);

        // Empty case: preserve Choice-compatible geometry and draw a zero-length path.
        if layout.columns.is_empty() {
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(x, y + geo.entry_height)
                    .horizontal(geo.width),
            )?;
            return Ok(());
        }

        let active_count = layout.columns.len();
        let exit_x = x + geo.width;
        let exit_y = y + geo.entry_height;
        let route_y = y + geo.height - ARC_RADIUS;
        let final_join_x = exit_x - ARC_RADIUS * 2;
        let final_spine_x = exit_x - ARC_RADIUS;
        let mut underpass_join_xs = Vec::new();
        let mut final_merge_starts = Vec::new();
        let mut flat_index = 0;

        if active_count > 1 {
            let top_y = y + ARC_RADIUS;
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(x, exit_y)
                    .arc(ARC_RADIUS, svg::Arc::WestToNorth)
                    .vertical(top_y - exit_y + ARC_RADIUS * 2)
                    .arc(ARC_RADIUS, svg::Arc::SouthToEast),
            )?;

            if let Some((last_column, earlier_columns)) = layout.columns[1..].split_last() {
                let section_ends: Vec<i64> = earlier_columns
                    .iter()
                    .map(|column_layout| x + column_layout.x_offset)
                    .collect();
                Self::emit_sectioned_horizontal(
                    backend,
                    h_dir,
                    top_y,
                    x + ARC_RADIUS * 2,
                    &section_ends,
                    x + last_column.x_offset,
                )?;
            }
        }

        for column in &self.columns {
            let flat_end = flat_index + column.len();
            let Some(column_layout) = layout
                .columns
                .iter()
                .find(|layout| layout.flat_start == flat_index && layout.flat_end == flat_end)
            else {
                flat_index = flat_end;
                continue;
            };

            let column_x = x + column_layout.x_offset;
            let column_y = y + column_layout.y_offset;
            let column_entry_y = column_y + column_layout.entry_height;
            let left_padding = if active_count > 1 {
                ARC_RADIUS * 2
            } else {
                Self::choice_inner_padding(column.len())
            };
            let branch_x = column_x + cmp::min(ARC_RADIUS, left_padding);
            let child_x = column_x + left_padding;
            let is_final_column =
                column_layout.flat_start == layout.columns.last().unwrap().flat_start;
            let route_x = column_x + column_layout.width;
            let mut column_merge_starts = Vec::new();

            // First active column: the node entry splits downward directly.
            if column_layout.flat_start == layout.columns[0].flat_start {
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(x, exit_y)
                        .horizontal(child_x - x),
                )?;
            // Later columns: route from the node entry above the first column, then branch down.
            } else {
                let top_y = y + ARC_RADIUS;
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(branch_x - ARC_RADIUS, top_y)
                        .arc(ARC_RADIUS, svg::Arc::WestToSouth)
                        .vertical(column_entry_y - top_y - ARC_RADIUS * 2)
                        .arc(ARC_RADIUS, svg::Arc::NorthToEast),
                )?;
            }

            // Multi-row column: add the vertical branch spine, mirroring Choice-style rows.
            if column.len() > 1 {
                let last_child_geo = &geo.children[flat_end - 1];
                let last_child_y = column_y + column_layout.child_y_offsets[column.len() - 1];
                let spine_bottom_y = last_child_y + last_child_geo.entry_height - ARC_RADIUS;
                let row_branch_ys: Vec<i64> = (1..column.len())
                    .map(|row_index| {
                        let child_geo = &geo.children[flat_index + row_index];
                        let child_y = column_y + column_layout.child_y_offsets[row_index];
                        child_y + child_geo.entry_height - ARC_RADIUS
                    })
                    .collect();
                Self::emit_incoming_column_spine(
                    backend,
                    h_dir,
                    column_x,
                    branch_x,
                    column_entry_y,
                    &row_branch_ys,
                    spine_bottom_y,
                    column_layout.flat_start == layout.columns[0].flat_start,
                )?;
            }

            for (row_index, child) in column.iter().enumerate() {
                let child_geo = &geo.children[flat_index + row_index];
                let child_y = column_y + column_layout.child_y_offsets[row_index];
                let child_entry_y = child_y + child_geo.entry_height;

                // Non-first rows enter from the column branch spine.
                if row_index > 0 {
                    backend.push_path(
                        svg::PathData::new(h_dir)
                            .move_to(branch_x, child_entry_y - ARC_RADIUS)
                            .arc(ARC_RADIUS, svg::Arc::NorthToEast)
                            .horizontal(child_x - branch_x - ARC_RADIUS),
                    )?;
                }

                backend.push_child(child, child_x, child_y, h_dir, child_geo)?;

                let child_right_x = child_x + child_geo.width;
                let padded_right_x = child_x + column_layout.max_child_width;

                // Single active column: exit exactly like Choice, straight to this node's end.
                if active_count == 1 {
                    // First row: the main Choice-compatible path exits straight through.
                    if row_index == 0 {
                        backend.push_path(
                            svg::PathData::new(h_dir)
                                .move_to(child_right_x, child_entry_y)
                                .horizontal_with_clearance(
                                    exit_x - child_right_x,
                                    child_entry_y - y,
                                    y + geo.height - child_entry_y,
                                ),
                        )?;
                    // Lower rows: curve upward into the shared right-side exit.
                    } else {
                        backend.push_path(
                            svg::PathData::new(h_dir)
                                .move_to(child_right_x, child_entry_y)
                                .horizontal_with_clearance(
                                    padded_right_x - child_right_x,
                                    child_entry_y - y,
                                    y + geo.height - child_entry_y,
                                )
                                .arc(ARC_RADIUS, svg::Arc::WestToNorth),
                        )?;
                        final_merge_starts.push(child_entry_y - ARC_RADIUS);
                    }
                // Final column in a multi-column node: alternatives merge into the final exit.
                } else if is_final_column {
                    // Row already on the node exit line: keep the final exit straight.
                    if child_entry_y == exit_y {
                        backend.push_path(
                            svg::PathData::new(h_dir)
                                .move_to(child_right_x, child_entry_y)
                                .horizontal(padded_right_x - child_right_x)
                                .horizontal(exit_x - padded_right_x),
                        )?;
                    // Vertically offset rows: curve into the shared final upward connector.
                    } else {
                        backend.push_path(
                            svg::PathData::new(h_dir)
                                .move_to(child_right_x, child_entry_y)
                                .horizontal(padded_right_x - child_right_x)
                                .arc(ARC_RADIUS, svg::Arc::WestToNorth),
                        )?;
                        final_merge_starts.push(child_entry_y - ARC_RADIUS);
                    }
                // Earlier columns: exit right, merge down, route below later columns, then rise to exit.
                } else {
                    backend.push_path(
                        svg::PathData::new(h_dir)
                            .move_to(child_right_x, child_entry_y)
                            .horizontal(padded_right_x - child_right_x)
                            .arc(ARC_RADIUS, svg::Arc::WestToSouth),
                    )?;
                    column_merge_starts.push(child_entry_y + ARC_RADIUS);
                }
            }

            if active_count > 1 && !is_final_column {
                column_merge_starts.sort_unstable();
                column_merge_starts.dedup();
                if let Some((&first_start, rest)) = column_merge_starts.split_first() {
                    let mut running_y = first_start;
                    for next_y in rest {
                        backend.push_path(
                            svg::PathData::new(h_dir)
                                .move_to(route_x, running_y)
                                .vertical(next_y - running_y),
                        )?;
                        running_y = *next_y;
                    }
                    backend.push_path(
                        svg::PathData::new(h_dir)
                            .move_to(route_x, running_y)
                            .vertical(route_y - ARC_RADIUS - running_y)
                            .arc(ARC_RADIUS, svg::Arc::NorthToEast),
                    )?;
                    underpass_join_xs.push(route_x + ARC_RADIUS);
                }
            }

            flat_index = flat_end;
        }

        underpass_join_xs.sort_unstable();
        underpass_join_xs.dedup();
        if let Some((&first_join_x, rest)) = underpass_join_xs.split_first() {
            let mut running_x = first_join_x;
            for next_x in rest {
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(running_x, route_y)
                        .horizontal(next_x - running_x),
                )?;
                running_x = *next_x;
            }
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(running_x, route_y)
                    .horizontal(final_join_x - running_x)
                    .arc(ARC_RADIUS, svg::Arc::WestToNorth),
            )?;
            final_merge_starts.push(route_y - ARC_RADIUS);
        }

        final_merge_starts.sort_unstable();
        final_merge_starts.dedup();
        final_merge_starts.retain(|start_y| *start_y >= exit_y + ARC_RADIUS);
        if let Some((&lowest_start, rest)) = final_merge_starts.split_last() {
            let mut running_y = lowest_start;
            for next_y in rest.iter().rev() {
                backend.push_path(
                    svg::PathData::new(h_dir)
                        .move_to(final_spine_x, running_y)
                        .vertical(next_y - running_y),
                )?;
                running_y = *next_y;
            }
            backend.push_path(
                svg::PathData::new(h_dir)
                    .move_to(final_spine_x, running_y)
                    .vertical(exit_y + ARC_RADIUS - running_y)
                    .arc(ARC_RADIUS, svg::Arc::SouthToEast),
            )?;
        }

        Ok(())
    }
}

impl<N> iter::FromIterator<Vec<N>> for MultiChoice<N> {
    fn from_iter<T: IntoIterator<Item = Vec<N>>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<N> Default for MultiChoice<N> {
    fn default() -> Self {
        Self {
            columns: Vec::default(),
            attributes: Attributes::default(),
        }
    }
}

impl<N> Node for MultiChoice<N>
where
    N: Node,
{
    fn entry_height(&self) -> i64 {
        self.compute_geometry().entry_height
    }

    fn height(&self) -> i64 {
        self.compute_geometry().height
    }

    fn width(&self) -> i64 {
        self.compute_geometry().width
    }

    fn draw(&self, x: i64, y: i64, h_dir: HDir) -> svg::Element {
        let geo = self.compute_geometry();
        self.draw_with_geometry(x, y, h_dir, &geo)
    }

    fn compute_geometry(&self) -> NodeGeometry {
        let children: Vec<NodeGeometry> = self
            .columns
            .iter()
            .flat_map(|column| column.iter().map(|child| child.compute_geometry()))
            .collect();
        let layout = self.build_layout(&children);

        // Empty case: match empty Choice geometry.
        if layout.columns.is_empty() {
            return NodeGeometry {
                entry_height: 0,
                height: 0,
                width: 0,
                children,
            };
        }

        // Single-column case: keep geometry compatible with Choice.
        if layout.columns.len() == 1 {
            let column = &layout.columns[0];
            return NodeGeometry {
                entry_height: column.entry_height,
                height: column.height,
                width: column.width,
                children,
            };
        }

        // Multi-column case: reserve top space for cross-column entry routes and
        // a right gutter for alternatives that must route around later columns.
        let width = layout.columns.last().map_or(0, |column| {
            column.x_offset + column.width + layout.exit_gutter
        });
        let max_column_bottom = layout
            .columns
            .iter()
            .map(|column| column.y_offset + column.height)
            .max()
            .unwrap_or(0);
        // Short children (including Empty) may leave less than one radius
        // below their connecting line. The underpass needs two downward bends
        // below every child exit, then two upward bends to the node exit.
        // Keep one further radius between the underpass and the bottom edge.
        let max_child_entry = layout
            .columns
            .iter()
            .flat_map(|column| {
                column
                    .child_y_offsets
                    .iter()
                    .zip(&children[column.flat_start..column.flat_end])
                    .map(move |(offset, child)| column.y_offset + offset + child.entry_height)
            })
            .max()
            .unwrap_or(0);
        NodeGeometry {
            entry_height: layout.top_padding + layout.columns[0].entry_height,
            height: cmp::max(
                max_column_bottom + ARC_RADIUS * 2,
                max_child_entry + ARC_RADIUS * 3,
            ),
            width,
            children,
        }
    }

    fn draw_with_geometry(&self, x: i64, y: i64, h_dir: HDir, geo: &NodeGeometry) -> svg::Element {
        draw_group_with_geometry(
            &self.attributes,
            "multichoice",
            "MultiChoice",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }

    fn render_with_geometry(
        &self,
        out: &mut svg::Renderer<'_>,
        x: i64,
        y: i64,
        h_dir: HDir,
        geo: &NodeGeometry,
    ) -> fmt::Result {
        render_group_with_geometry(
            out,
            &self.attributes,
            "multichoice",
            "MultiChoice",
            x,
            y,
            geo,
            |backend| self.emit_with_geometry(backend, x, y, h_dir, geo),
        )
    }
}

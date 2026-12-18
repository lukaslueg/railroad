//! Generate the self-contained review page with `cargo run --example visuals`.
//!
//! Add a case to the relevant section in visuals/. Give it a stable local ID,
//! a short title and a check someone can perform from the picture alone.
//! Use `case` for a node between circles, `standalone` for independent diagrams,
//! and `compare` for two renderings that need to be inspected together.
//! Keep exact measurements and serialization contracts in the Rust tests.

use railroad::*;

// Only heterogeneous collections need boxing. Keep the node constructors
// visible in the cases so a reviewer can reproduce the layout in isolation.
macro_rules! nodes {
    ($($node:expr),* $(,)?) => {
        vec![$(Box::new($node) as Box<dyn Node>),*]
    };
}
macro_rules! seq {
    ($($node:expr),+ $(,)?) => { Sequence::new(nodes![$($node),+]) };
}
macro_rules! choice {
    ($($node:expr),+ $(,)?) => { Choice::new(nodes![$($node),+]) };
}
macro_rules! stack {
    ($($node:expr),+ $(,)?) => { Stack::new(nodes![$($node),+]) };
}

fn term(text: &str) -> Terminal {
    Terminal::new(text.to_owned())
}

fn rule(text: &str) -> NonTerminal {
    NonTerminal::new(text.to_owned())
}

fn comment(text: &str) -> Comment {
    Comment::new(text.to_owned())
}

fn rail(node: impl Node + 'static) -> impl Node {
    seq!(SimpleStart, node, SimpleEnd)
}

#[path = "visuals/basics.rs"]
mod basics;
#[path = "visuals/layout.rs"]
mod layout;
#[path = "visuals/page.rs"]
mod page;
#[path = "visuals/routes.rs"]
mod routes;

use page::Section;

fn main() -> std::io::Result<()> {
    let sections = [
        basics::primitives(),
        basics::text(),
        basics::boxes(),
        basics::annotations(),
        routes::sequence(),
        routes::optional(),
        routes::subsequence(),
        routes::bypass(),
        routes::choice(),
        routes::multichoice(),
        routes::repeat(),
        routes::stack(),
        layout::grids(),
        layout::alignment(),
        layout::scale(),
        layout::arrows(),
        basics::links(),
        basics::themes(),
        layout::composition(),
    ];
    std::fs::write("examples/visuals.html", page::render(&sections))
}

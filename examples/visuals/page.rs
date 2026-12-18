//! Keep page markup out of the examples. The generated file also ships as a
//! standalone CI artifact, so it needs no scripts, server or external styles.

use std::collections::HashSet;
use std::fmt::Write;

use railroad::{DEFAULT_CSS, Diagram, Node, Theme, svg::encode_minimal as escape};

use super::rail;

pub struct Section {
    id: &'static str,
    title: &'static str,
    cases: Vec<Case>,
}

struct Case {
    id: String,
    title: &'static str,
    check: &'static str,
    diagrams: String,
}

impl Section {
    pub fn new(id: &'static str, title: &'static str) -> Self {
        Self {
            id,
            title,
            cases: Vec::new(),
        }
    }

    pub fn case(
        &mut self,
        id: &str,
        title: &'static str,
        check: &'static str,
        node: impl Node + 'static,
    ) {
        self.standalone(id, title, check, rail(node));
    }

    pub fn standalone(
        &mut self,
        id: &str,
        title: &'static str,
        check: &'static str,
        node: impl Node,
    ) {
        self.show(id, title, check, diagram(node, Theme::Light));
    }

    pub fn compare(
        &mut self,
        id: &str,
        title: &'static str,
        check: &'static str,
        top: impl Node + 'static,
        bottom: impl Node + 'static,
    ) {
        self.show(
            id,
            title,
            check,
            diagram(rail(top), Theme::Light) + &diagram(rail(bottom), Theme::Light),
        );
    }

    pub fn show(&mut self, id: &str, title: &'static str, check: &'static str, diagrams: String) {
        self.cases.push(Case {
            id: format!("{}-{id}", self.id),
            title,
            check,
            diagrams,
        });
    }
}

pub fn diagram(node: impl Node, theme: Theme) -> String {
    let mut diagram = Diagram::new(node);
    diagram.set_theme(theme);
    format!(
        r#"<div style="width:{}px">{diagram}</div>"#,
        diagram.width()
    )
}

pub fn render(sections: &[Section]) -> String {
    let mut ids = HashSet::from(["top"]);
    let mut nav = String::new();
    let mut body = String::new();
    let mut count = 0;
    for section in sections {
        let id = section.id;
        let title = escape(section.title);
        assert!(ids.insert(id), "duplicate section #{id}");
        assert!(!section.cases.is_empty(), "empty section #{id}");
        let n = section.cases.len();
        count += n;
        writeln!(nav, r##"<a href="#{id}">{title} <span>{n}</span></a>"##).unwrap();
        writeln!(
            body,
            r##"<section id="{id}"><h2><a href="#{id}">{title}</a></h2>"##
        )
        .unwrap();
        for case in &section.cases {
            let id = case.id.as_str();
            assert!(ids.insert(id), "duplicate case #{id}");
            writeln!(
                body,
                r##"<figure id="{id}">
<figcaption><h3><a href="#{id}">{} <code>#{id}</code></a></h3>
<p>{}</p></figcaption>
<div class="diagrams">{}</div>
</figure>"##,
                escape(case.title),
                escape(case.check),
                case.diagrams
            )
            .unwrap();
        }
        body.push_str("</section>\n");
    }
    let styles = include_str!("page.css");
    let guides = if cfg!(feature = "visual-debug") {
        r#"<label><input type="checkbox" checked> Show debug guides</label>"#
    } else {
        ""
    };
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Railroad visual checks</title>
<style>
{DEFAULT_CSS}
{styles}
</style>
</head>
<body>
<nav aria-label="Sections"><a href="#top">All checks <span>{count}</span></a>
{guides}
{nav}</nav>
<main id="top">
<header>
<h1>Railroad visual checks</h1>
<p>{count} cases. Follow the rails from left to right and loops back from right to left.
Red rectangles stand in for children with deliberately unusual dimensions.</p>
<p>Inspect the rendered picture for gaps, overlaps and clipped arrows. Scroll wide diagrams sideways.
Each heading links to its case. Report the case ID, what you saw and what you expected.</p>
</header>
{body}</main>
</body>
</html>
"##
    )
}

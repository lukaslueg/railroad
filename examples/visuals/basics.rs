use super::*;

pub fn primitives() -> Section {
    let mut s = Section::new("primitives", "Primitives");
    s.case(
        "rule",
        "Single nonterminal",
        "Look for square corners and a bold label. Each rail meets Foo halfway up its side.",
        rule("Foo"),
    );
    s.standalone(
        "bars",
        "Double bars",
        "Each pair of vertical bars straddles the rail. The two inner rails meet the rounded \
        token at mid-height.",
        seq!(Start, term("middle"), End),
    );
    s.standalone(
        "continuations",
        "Omitted input",
        "Count three separate dots at each end and between the rules. All nine share a \
        baseline. The outer groups fade toward the edges. The middle dots are equally dark.",
        seq!(
            ContinuationStart,
            rule("expr"),
            Continuation,
            rule("tail"),
            ContinuationEnd
        ),
    );
    s.compare(
        "depth",
        "Extra space below the rail",
        "The two boxes have the same width and the same distance from the top to the rail. \
        Only the bottom edge moves down in the second diagram.",
        Debug::new(20, 30, 50),
        Debug::new(20, 50, 50),
    );
    s
}

pub fn text() -> Section {
    let mut s = Section::new("text", "Text");
    const LONG: &str =
        "This is a very long text that should not escape its bounding box, like ever...";
    s.compare(
        "long",
        "Long rule and literal",
        "Read the first and last characters in both boxes. The bold rule above and the regular \
        literal below should both fit without touching either edge.",
        rule(LONG),
        term(LONG),
    );
    s.case(
        "comment",
        "Long comment",
        "The italic text sits between two short rails. Look for a clear gap at both ends of \
        the text.",
        comment(LONG),
    );
    s.case(
        "cjk",
        "Wide glyphs",
        "All three characters in 大家好 fit inside the rounded box with space on both sides.",
        term("大家好"),
    );
    s.case(
        "fullwidth",
        "Fullwidth comment",
        "Read six fullwidth letters between the two rails. Neither rail touches a letter.",
        comment("ｆｏｏｂａｒ"),
    );
    s.case(
        "mixed",
        "Emoji and fullwidth caption",
        "The caption fits inside the dashed frame. The rule below has space for the three \
        characters and the gymnast, even if a fallback font draws the emoji.",
        LabeledBox::new(
            rule("大家好 🤸"),
            comment("ｆｏｏｂａｒｆｏｏｂａｒｆｏｏｂａｒ"),
        ),
    );
    s.case(
        "entities",
        "Literal punctuation",
        "Read a < b, x & y and z > 0. Check that the angle brackets and ampersand appear once \
        each, with no entity names.",
        seq!(term("a < b"), rule("x & y"), comment("z > 0")),
    );
    s.case(
        "accent",
        "Combining accent",
        "Both tokens read café. The accent sits over the last letter in each box and the two \
        boxes have equal widths.",
        seq!(term("café"), term("cafe\u{301}")),
    );
    s
}

pub fn boxes() -> Section {
    let mut s = Section::new("boxes", "LabeledBox");
    s.compare(
        "caption",
        "Space for the label",
        "The top frame hugs Foo. The lower frame grows above and to the right to fit the long \
        caption. Its rail still passes through Foo.",
        LabeledBox::without_label(rule("Foo")),
        LabeledBox::new(rule("Foo"), comment("Read the docs regarding foo!")),
    );
    s.case(
        "token",
        "A token as a label",
        "Bar! sits above Foo inside one frame. Only Foo connects to the circles.",
        LabeledBox::new(term("Foo"), term("Bar!")),
    );
    s.case(
        "empty",
        "Empty body",
        "Trace a straight rail below Do nothing and a rail through bar below Do something. \
        Neither caption interrupts its path.",
        choice!(
            LabeledBox::new(Empty, comment("Do nothing")),
            LabeledBox::new(term("bar"), comment("Do something"))
        ),
    );
    s.compare(
        "collapsed",
        "Empty body and label",
        "With both children empty, the frame disappears. Compare the distance between the \
        circles with the bare Empty below.",
        LabeledBox::new(Empty, Empty),
        Empty,
    );
    s
}

fn ahead<N>(inner: N) -> Annotation<LabeledBox<N, Comment>> {
    Annotation::new_ahead(LabeledBox::new(
        inner,
        comment("Must not match ahead; consumes no input"),
    ))
}

fn behind<N>(inner: N) -> Annotation<LabeledBox<N, Comment>> {
    Annotation::new_behind(LabeledBox::new(
        inner,
        comment("Must not match behind; consumes no input"),
    ))
}

pub fn annotations() -> Section {
    let mut s = Section::new("annotations", "Annotation");
    s.case(
        "neutral",
        "Plain checkpoint",
        "An exclamation mark sits in the diamond. A dashed vertical line connects its bottom \
        tip to the center of the label frame.",
        Annotation::new(LabeledBox::new(term("body"), comment("Custom label"))),
    );
    s.case(
        "ahead",
        "Look ahead in both directions",
        "The top diamond points right and the bottom diamond points left. Each wavy arrow has \
        two wings joined at the tip.",
        Repeat::new(
            Annotation::new_ahead(term("ahead")),
            Annotation::new_ahead(term("ahead")),
        ),
    );
    s.case(
        "behind",
        "Look behind in both directions",
        "The top diamond points left and the bottom diamond points right, against the \
        direction of travel on each rail.",
        Repeat::new(
            Annotation::new_behind(term("behind")),
            Annotation::new_behind(term("behind")),
        ),
    );
    s.case(
        "choice",
        "Look ahead over a choice",
        "Follow the main line through the right-pointing diamond to ASCII. The quote, \
        backslash and CR occupy three separate branches below the diamond.",
        seq!(
            ahead(choice!(term("\""), term("\\"), rule("CR"))),
            rule("ASCII")
        ),
    );
    s.case(
        "nested",
        "Two checkpoints inside a loop",
        "The two diamonds share a baseline with ASCII. Check that the upper skip clears both \
        diamonds and the lower loop clears both frames.",
        Optional::new(Repeat::new(
            seq!(
                ahead(seq!(term("\""), term("##"))),
                seq!(ahead(rule("CR")), rule("ASCII"))
            ),
            Empty,
        )),
    );
    s.case(
        "sequence",
        "Look behind after a number",
        "The diamond after DECIMAL points left. In the box below it, START_OF_INPUT remains to \
        the left of 0.",
        seq!(
            rule("DECIMAL"),
            behind(seq!(rule("START_OF_INPUT"), term("0")))
        ),
    );
    s.case(
        "return",
        "Look ahead on the return rail",
        "Start on the right of the lower rail. Pass the comma, then the left-pointing diamond. \
        The end token sits below that diamond.",
        Repeat::new(rule("item"), seq!(ahead(term("end")), term(","))),
    );
    s
}

pub fn links() -> Section {
    let mut s = Section::new("links", "Link");
    let link = || Link::new(term("Primitives"), "#primitives".to_owned());
    let mut blank = link();
    blank.set_target(Some(LinkTarget::Blank));
    s.compare(
        "targets",
        "Same tab and new tab",
        "Only the tokens should be clickable. Click the upper token to jump to Primitives \
        in this tab, then go back. Click the lower token to open Primitives in a new tab \
        or window. This tab should stay here.",
        link(),
        blank,
    );
    s
}

pub fn themes() -> Section {
    let mut s = Section::new("themes", "Themes");
    let sample = seq!(
        ContinuationStart,
        term("let"),
        rule("name"),
        Annotation::new_ahead(LabeledBox::new(term("="), comment("next"))),
        ContinuationEnd
    );
    for (id, title, first, second, check) in [
        (
            "default",
            "Light and Dark",
            Theme::Light,
            Theme::Dark,
            "Check for faint grids and three dots at each end. The wavy arrow must remain \
            visible when the background turns dark.",
        ),
        (
            "safe",
            "Light and Dark render-safe",
            Theme::LightRendersafe,
            Theme::DarkRendersafe,
            "Look for two solid backgrounds without grid lines. The dashed frame and the \
            connector below the diamond should be visible on both.",
        ),
        (
            "book",
            "Rust and Coal",
            Theme::Rust,
            Theme::Coal,
            "Look for a tan frame on the light background and a blue frame on the dark one. \
            Check that the italic caption stays legible in each.",
        ),
        (
            "night",
            "Navy and Ayu",
            Theme::Navy,
            Theme::Ayu,
            "Compare two dark grids. The frame below the diamond changes from blue to amber. \
            Check that all three continuation dots remain visible on each side.",
        ),
    ] {
        s.show(
            id,
            title,
            check,
            page::diagram(&sample, first) + &page::diagram(&sample, second),
        );
    }
    s
}

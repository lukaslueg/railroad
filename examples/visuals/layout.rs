use super::*;
use railroad::{HorizontalAlignment as HAlign, VerticalAlignment as VAlign};

pub fn grids() -> Section {
    let mut s = Section::new("grids", "Grids");
    s.standalone(
        "caption",
        "VerticalGrid with caption",
        "The comment starts beneath the row containing 42. A blank strip separates it from the \
        rail.",
        VerticalGrid::new(nodes![
            seq!(SimpleStart, term("42"), SimpleEnd),
            comment("This is the answer")
        ]),
    );
    s.standalone(
        "rows",
        "Two independent rows",
        "The circle row and double-bar row start at the same left edge. No path connects them \
        vertically.",
        VerticalGrid::new(nodes![
            seq!(SimpleStart, Debug::new(15, 40, 10), SimpleEnd),
            seq!(Start, Debug::new(25, 35, 5), End)
        ]),
    );
    s.standalone(
        "side",
        "HorizontalGrid with caption",
        "The comment sits to the right of the end circle with a clear gap between the two.",
        HorizontalGrid::new(nodes![
            seq!(SimpleStart, term("42"), SimpleEnd),
            comment("This is the answer")
        ]),
    );
    s.standalone(
        "columns",
        "Different baselines",
        "The rows sit side by side with their boxes aligned at the top. The rail through the \
        right box sits lower. No line bridges the two diagrams.",
        HorizontalGrid::new(nodes![
            seq!(SimpleStart, Debug::new(15, 40, 10), SimpleEnd),
            seq!(Start, Debug::new(25, 35, 5), End)
        ]),
    );
    s
}

pub fn alignment() -> Section {
    // The frame makes the bounds of the alignment padding visible.
    let framed = |text: &str, width, height, horizontal, vertical, connect| {
        LabeledBox::without_label(Alignment::new(
            comment(text),
            width,
            height,
            horizontal,
            vertical,
            connect,
        ))
    };

    let mut s = Section::new("alignment", "Alignment");
    s.case(
        "positions",
        "Equal frames",
        "From top to bottom the comments sit at the upper left, center and lower right. Each \
        rail meets its comment at the same height on both sides.",
        choice!(
            framed("Start / Top", 240, 61, HAlign::Start, VAlign::Top, true),
            framed(
                "Centered / Centered",
                240,
                61,
                HAlign::Centered,
                VAlign::Centered,
                true
            ),
            framed("End / Bottom", 240, 61, HAlign::End, VAlign::Bottom, true)
        ),
    );
    s.case(
        "nested",
        "Frames inside a stack",
        "The inner frame sits at the left and halfway down the outer body. Its text sits at \
        the bottom right. The last row grows to fit its comment.",
        stack!(
            framed("Start / Top", 320, 71, HAlign::Start, VAlign::Top, true),
            LabeledBox::new(
                Alignment::new(
                    framed(
                        "Inner: End / Bottom",
                        220,
                        41,
                        HAlign::End,
                        VAlign::Bottom,
                        true
                    ),
                    320,
                    91,
                    HAlign::Start,
                    VAlign::Centered,
                    true
                ),
                comment("Outer: Start / Centered")
            ),
            framed(
                "Natural size exceeds 60 x 10",
                60,
                10,
                HAlign::End,
                VAlign::Bottom,
                true
            )
        ),
    );
    s.case(
        "return",
        "Start and end on the return rail",
        "On the lower loop, start is on the physical right and end on the left. The two \
        comments occupy opposite corners.",
        Repeat::new(
            comment("Forward path"),
            choice!(
                framed(
                    "Start = right / Top",
                    240,
                    61,
                    HAlign::Start,
                    VAlign::Top,
                    true
                ),
                framed(
                    "End = left / Bottom",
                    240,
                    61,
                    HAlign::End,
                    VAlign::Bottom,
                    true
                )
            ),
        ),
    );
    s.case(
        "minima",
        "Small or negative minima",
        "Check for snug frames around all three comments. No minimum should clip the lettering \
        or add a blank row.",
        stack!(
            framed(
                "0 x 0: natural size",
                0,
                0,
                HAlign::Centered,
                VAlign::Bottom,
                true
            ),
            framed(
                "-40 x -10: natural size",
                -40,
                -10,
                HAlign::End,
                VAlign::Centered,
                true
            ),
            framed(
                "20 x 10: natural size",
                20,
                10,
                HAlign::Start,
                VAlign::Top,
                true
            )
        ),
    );
    s.case(
        "empty",
        "Empty children",
        "Below the three labels, look for a straight rail with no extra height, a centered \
        rail and a bottom rail. None should cross a label.",
        choice!(
            LabeledBox::new(
                Alignment::new(Empty, 240, 0, HAlign::Start, VAlign::Top, true),
                comment("Empty: no minimum height")
            ),
            LabeledBox::new(
                Alignment::new(Empty, 240, 31, HAlign::Centered, VAlign::Centered, true),
                comment("Empty: centered rail")
            ),
            LabeledBox::new(
                Alignment::new(Empty, 240, 31, HAlign::End, VAlign::Bottom, true),
                comment("Empty: bottom rail")
            )
        ),
    );
    s.standalone(
        "blank",
        "Independent comments",
        "Check the upper left, center and lower right positions. Only short stubs extend \
        from the frame edges. Leave the space between each stub and the text blank.",
        HorizontalGrid::new(nodes![
            framed("Start / Top", 180, 61, HAlign::Start, VAlign::Top, false),
            framed(
                "Centered",
                180,
                61,
                HAlign::Centered,
                VAlign::Centered,
                false
            ),
            framed("End / Bottom", 180, 61, HAlign::End, VAlign::Bottom, false)
        ]),
    );
    let aligned = |connect| Alignment::new(Empty, 100, 0, HAlign::Start, VAlign::Top, connect);
    s.compare(
        "padding",
        "Connect or leave a gap",
        "The upper rail is continuous and has no arrowhead. Below, the same two endpoints face \
        each other across an open gap.",
        aligned(true),
        aligned(false),
    );
    let corner = || {
        LabeledBox::without_label(Alignment::new(
            term("x"),
            48,
            42,
            HAlign::Start,
            VAlign::Bottom,
            false,
        ))
    };
    s.case(
        "corner",
        "Bottom corner in both directions",
        "The x sits at bottom left on the forward rail and bottom right on the return. The \
        gaps on the opposite sides are deliberate.",
        Repeat::new(corner(), corner()),
    );
    s
}

pub fn scale() -> Section {
    let mut s = Section::new("scale", "Scale corner cases");
    let halves = || {
        choice!(
            Scale::new(Debug::new(11, 22, 45), 0.5),
            Scale::new_precise(Debug::new(11, 22, 45), 0.5)
        )
    };
    s.compare(
        "half",
        "Half units",
        "Halve a width of 45 and an entry height of 11. Compare the right edges at 6× \
        below. The adjusted box on the upper branch fills its slot. The precise one on \
        the lower branch ends slightly to its left.",
        halves(),
        Scale::new(halves(), 6.0),
    );
    let tiny = || Scale::new(Debug::new(11, 22, 45), 0.0001);
    s.standalone(
        "tiny",
        "Tiny and zero widths",
        "The middle frame is shortest and the right one tallest. The one-unit box in the \
        first frame can look like a light seam. Check the same child between two rails \
        at 32× below. Both rails should touch the red box at mid-height.",
        VerticalGrid::new(nodes![
            HorizontalGrid::new(nodes![
                LabeledBox::new(tiny(), comment("Clamped to one unit")),
                LabeledBox::new(Scale::new(Empty, 0.5), comment("Empty stays empty")),
                LabeledBox::new(
                    Scale::new(Debug::new(11, 22, 0), 0.5),
                    comment("Zero width, nonzero height")
                )
            ]),
            Scale::new(
                Alignment::new(tiny(), 17, 8, HAlign::Centered, VAlign::Centered, true),
                32.0
            )
        ]),
    );
    s.compare(
        "rounding",
        "An exact multiple",
        "Scaling 25 by 0.28 gives 7. The circles and rails should line up with the reference \
        below. The scaled box has a thinner outline.",
        Scale::new(Debug::new(25, 50, 25), 0.28),
        Debug::new(7, 14, 7),
    );
    s.compare(
        "zero",
        "Zero scale",
        "The token should vanish completely. Compare the endpoints and connecting line with \
        Empty below.",
        Scale::new(term("hidden"), 0.0),
        Empty,
    );
    s.case(
        "nested",
        "Nested scales on the return path",
        "The upper choice allows a route below item. On the lower loop read separator heading \
        left and repeat separator heading right. Check every join between scales.",
        Repeat::new(
            Scale::new(choice!(term("item"), Empty), 1.25),
            Scale::new(
                Scale::new(
                    Repeat::new(term("separator"), comment("repeat separator")),
                    0.65,
                ),
                1.25,
            ),
        ),
    );
    s.case(
        "alter",
        "Scaled ALTER TABLE",
        "The stack is at 0.85× with children from 0.6× to 1.8×. Check the baseline through \
        ALTER TABLE, clearance above IF EXISTS and the large comma on the return loop.",
        Scale::new(
            stack!(
                seq!(
                    Scale::new(term("ALTER"), 1.7),
                    Scale::new(term("TABLE"), 0.85),
                    Scale::new(Optional::new(seq!(rule("schema-name"), term("."))), 0.6),
                    Scale::new(rule("table-name"), 1.2)
                ),
                LabeledBox::new(
                    choice!(
                        seq!(
                            Scale::new(term("RENAME"), 0.9),
                            Scale::new(term("TO"), 1.4),
                            Scale::new(rule("new-table-name"), 0.75)
                        ),
                        seq!(
                            Scale::new(term("ADD"), 1.15),
                            Scale::new(Optional::new(term("COLUMN")), 0.8),
                            Scale::new(rule("column-def"), 1.6)
                        ),
                        seq!(
                            Scale::new(term("DROP"), 0.85),
                            Scale::new(Optional::new(seq!(term("IF"), term("EXISTS"))), 1.1),
                            Repeat::new(
                                Scale::new(rule("column-name"), 0.9),
                                Scale::new(term(","), 1.8)
                            )
                        )
                    ),
                    Scale::new(comment("Choose an alteration"), 1.05)
                )
            ),
            0.85,
        ),
    );
    s
}

pub fn arrows() -> Section {
    let mut s = Section::new("arrows", "Arrowhead clearance");
    s.case(
        "top",
        "Empty top row at 4×",
        "The upper rail stays plain across its entire length. Check just above it for \
        fragments of an arrowhead.",
        Scale::new(choice!(Empty, term("long alternative")), 4.0),
    );
    s.case(
        "bottom",
        "Empty bottom row at 4×",
        "The lower rail stays plain, with no arrowhead protruding below it.",
        Scale::new(choice!(term("long alternative"), Empty), 4.0),
    );
    s.case(
        "tiny",
        "Tiny outer rows at 4×",
        "The two tiny tokens leave long stretches of rail to their right. Both stretches \
        should be straight and free of arrowheads.",
        Scale::new(
            choice!(
                Scale::new(term("tiny"), 0.2),
                term("long alternative"),
                Scale::new(term("tiny"), 0.2)
            ),
            4.0,
        ),
    );
    s.case(
        "column",
        "One MultiChoice column at 4×",
        "Neither empty outer branch has a clipped or protruding arrowhead. The middle token \
        stays clear of both branches.",
        Scale::new(
            MultiChoice::new(vec![nodes![Empty, term("long alternative"), Empty]]),
            4.0,
        ),
    );
    s.case(
        "stack",
        "Empty last row at 4×",
        "The middle rail has a left arrow. The long lower rail turns up on the right without \
        an arrowhead.",
        Scale::new(stack!(term("wide child"), Empty), 4.0),
    );
    s.case(
        "return",
        "Choice on the return loop at 4×",
        "Read the lower choice from the right. Its two outer rails stay plain. The long \
        forward rail above it still points right.",
        Repeat::new(
            term("forward"),
            Scale::new(choice!(Empty, term("long alternative"), Empty), 4.0),
        ),
    );
    let skip = |width| Optional::new(Debug::new(10, 20, width));
    s.compare(
        "threshold",
        "One unit past the threshold",
        "The top arch spans 50 units and has no arrow. The lower one spans 51 and gains one \
        centered right arrow.",
        skip(50),
        skip(51),
    );
    let high = || Optional::new(Debug::new(100, 110, 70));
    s.case(
        "vertical",
        "Vertical arrows around a tall box",
        "On the top arch the left arrow points up and the right arrow down. On the return arch \
        both directions reverse. Follow each arch around its box.",
        Repeat::new(high(), high()),
    );
    s
}

pub fn composition() -> Section {
    let mut s = Section::new("composition", "Combined layouts");
    s.case(
        "loops",
        "Choice between loops",
        "Skip Stack2 and Stack4 and trace Stack1 to Stack3. Follow the comma back under \
        the stack without entering the x loop. The lower return labeled 1-6 times belongs \
        only to x.",
        choice!(
            Repeat::new(
                seq!(
                    choice!(
                        term("Foo"),
                        seq!(
                            Optional::new(term("BarNoodle")),
                            term("NoodleBox"),
                            term("foo")
                        ),
                        term("More"),
                        term("42")
                    ),
                    stack!(
                        rule("Stack1"),
                        Optional::new(rule("Stack2")),
                        rule("Stack3"),
                        Optional::new(rule("Stack4"))
                    )
                ),
                term(",")
            ),
            Repeat::new(term("x"), comment("1-6 times"))
        ),
    );
    s.case(
        "alter",
        "ALTER TABLE with nested frames",
        "Skip the schema and dot together. The second row offers RENAME or ADD. The inner \
        dashed frame encloses only the RENAME branch.",
        stack!(
            seq!(
                term("ALTER"),
                term("TABLE"),
                Optional::new(seq!(term("schema-name"), term("."))),
                term("table-name")
            ),
            LabeledBox::new(
                choice!(
                    LabeledBox::new(
                        seq!(term("RENAME"), term("TO"), term("new-table-name")),
                        comment("Wow")
                    ),
                    seq!(
                        term("ADD"),
                        Optional::new(term("COLUMN")),
                        rule("column-def")
                    )
                ),
                comment("Foo")
            )
        ),
    );
    s.case(
        "join",
        "Optional join condition",
        "Skip the entire clause, or select ON expr or USING. The comma loop repeats only \
        column-name and stays between the parentheses.",
        Optional::new(choice!(
            seq!(term("ON"), rule("expr")),
            seq!(
                term("USING"),
                term("("),
                Repeat::new(term("column-name"), term(",")),
                term(")")
            )
        )),
    );
    s.case(
        "macro",
        "Macro or expression",
        "After the first comma, take the lower expression or enter the macro call. Inside the \
        call you can skip every argument and still reach the closing parenthesis.",
        seq!(
            rule("$i:expr"),
            term(","),
            choice!(
                seq!(
                    rule("$submac:ident"),
                    term("!("),
                    Optional::new(Repeat::new(rule("$args:tt"), Empty)),
                    term(")")
                ),
                rule("$f:expr")
            )
        ),
    );
    s.case(
        "frame",
        "Framed macro arguments",
        "The outer branch can skip the whole invocation via Macro-internal. Inside the other \
        branch, only the parentheses and argument loop belong inside the frame. The trailing \
        comma stays outside.",
        choice!(
            comment("Macro-internal"),
            seq!(
                rule("$i:expr"),
                term(","),
                choice!(
                    seq!(
                        rule("$submac:ident"),
                        term("!"),
                        LabeledBox::without_label(seq!(
                            term("("),
                            Optional::new(Repeat::new(rule("$args:tt"), Empty)),
                            term(")")
                        )),
                        term(",")
                    ),
                    rule("$f:expr")
                ),
                rule("$g:expr")
            )
        ),
    );
    s
}

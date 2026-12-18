use super::*;
use railroad::{HorizontalAlignment as HAlign, VerticalAlignment as VAlign};

pub fn sequence() -> Section {
    let mut s = Section::new("sequence", "Sequence");
    s.compare(
        "empty",
        "Empty sequence",
        "Compare no children above with a single Empty below. Both pairs of circles line up, \
        connected by one unbroken rail.",
        Sequence::<Empty>::default(),
        Sequence::new(vec![Empty]),
    );
    s.case(
        "offset",
        "Different entry heights",
        "The wider box starts higher than the narrow box. The rail between them stays \
        horizontal.",
        seq!(Debug::new(20, 30, 10), Debug::new(30, 50, 70)),
    );
    s.case(
        "depth",
        "Different depths",
        "The first two boxes share a top edge. The third starts higher. Check for one \
        level rail across all three.",
        seq!(
            Debug::new(20, 30, 10),
            Debug::new(20, 50, 50),
            Debug::new(30, 50, 70)
        ),
    );
    s.case(
        "middle",
        "Empty between tokens",
        "The middle child leaves a straight stretch of rail, with no gap or mark halfway along \
        it.",
        seq!(term("left"), Empty, term("right")),
    );
    s
}

pub fn optional() -> Section {
    let mut s = Section::new("optional", "Optional");
    s.case(
        "top",
        "Entry at the top edge",
        "The straight path meets the top corners of the red box. The short arch above it stays \
        clear.",
        Optional::new(Debug::new(0, 20, 10)),
    );
    s.case(
        "high",
        "Room above the baseline",
        "Both bends rise above the top edge and rejoin the baseline at equal distances from \
        the box.",
        Optional::new(Debug::new(25, 45, 20)),
    );
    s.case(
        "wide",
        "Wide child",
        "Follow the upper path around the entire box. The flat segment over the box has no \
        arrow at this width.",
        Optional::new(Debug::new(30, 50, 50)),
    );
    s.case(
        "empty",
        "Empty child",
        "Look for a small rounded arch over an uninterrupted straight path. The two upper \
        bends meet at the crown.",
        Optional::new(Empty),
    );
    s
}

pub fn subsequence() -> Section {
    let mut s = Section::new("subsequence", "Subsequence");
    s.case(
        "letters",
        "Skip the middle letter",
        "Trace AC by dipping below B. You can also read A, B, C, AB, BC and ABC. Follow the \
        top rail as far as it goes. It must drop before C, so you cannot skip all three.",
        Subsequence::new(vec![term("A"), term("B"), term("C")]),
    );
    s.compare(
        "empty",
        "No children or one Empty",
        "Both diagrams should reduce to the same short line between the circles. Neither \
        should have a bypass.",
        Subsequence::<Empty>::default(),
        Subsequence::new(vec![Empty]),
    );
    s.case(
        "pair",
        "Two empty children",
        "Find one smooth arch above the left half and one below the right half. They meet the \
        baseline at separate junctions.",
        Subsequence::new(vec![Empty, Empty]),
    );
    let first_pair = || vec![Debug::new(0, 1, 1), Debug::new(60, 61, 1)];
    let mut children = first_pair();
    children.extend([Debug::new(1, 80, 1), Debug::new(0, 1, 100)]);
    s.compare(
        "narrow",
        "Narrow children with unequal depths",
        "The arch clears the second mark and the deep loop clears the third. In the 3.5× \
        view below, find the short red mark on the rail before the tall one.",
        Subsequence::new(children),
        Scale::new(Subsequence::new(first_pair()), 3.5),
    );
    s.case(
        "nested",
        "Nested selections",
        "Trace a path through B and D that skips optional and C. Check that the small arches \
        over optional and C stay separate from the outer one.",
        Subsequence::new(nodes![
            Empty,
            Optional::new(term("optional")),
            choice!(term("A"), term("B")),
            Subsequence::new(vec![term("C"), term("D")]),
        ]),
    );
    s.case(
        "return",
        "Reverse selection",
        "On the return trip both bypass arrows point left. Trace option B alone, option A \
        alone and B followed by A.",
        Repeat::new(
            term("item"),
            Subsequence::new(vec![term("option A"), term("option B")]),
        ),
    );
    s
}

pub fn bypass() -> Section {
    let mut s = Section::new("bypass", "Bypass");
    s.case(
        "prefix",
        "new_prefix",
        "Follow the upper rail past all letters. Both inner curves rise, so the other routes \
        are A, AB and ABC. There should be no arrowheads over these short tokens.",
        Bypass::new_prefix(term("A"), vec![term("B"), term("C")]),
    );
    s.case(
        "around",
        "new_around",
        "The inner curves drop before B and rise after B. Trace B, AB, BC, ABC or skip \
        everything. Try to get from A to C without passing through B. That should be impossible.",
        Bypass::new_around(vec![term("A")], term("B"), vec![term("C")]),
    );
    s.case(
        "suffix",
        "new_suffix",
        "Both inner curves descend. Start at any letter and finish at C to read ABC, BC or C. \
        You can also stay above all three.",
        Bypass::new_suffix(vec![term("A"), term("B")], term("C")),
    );
    s.case(
        "centers",
        "Arrow placement",
        "Look for a right arrow centered over each word. The one above time should line up \
        with the label even though the next curve joins farther right.",
        Bypass::new_around(
            vec![rule("weekday")],
            rule("date"),
            vec![rule("time"), rule("zone")],
        ),
    );
    s.compare(
        "single",
        "Single core and Optional",
        "Compare the lone core above with Optional below. The endpoints, token and curves \
        should line up exactly.",
        Bypass::new_around(vec![], term("only"), vec![]),
        Optional::new(term("only")),
    );
    s.case(
        "offset",
        "Unequal entry heights",
        "The rail meets the first box near its bottom, the middle near its top and the last \
        halfway up. The four curves go up, down, up, down. The upper rail clears all boxes.",
        Bypass::new_around(
            vec![Debug::new(80, 85, 16)],
            Debug::new(5, 85, 32),
            vec![Debug::new(10, 20, 16)],
        ),
    );
    s.case(
        "narrow",
        "Empty neighbors",
        "The inner bends meet opposite sides of the thin red core. Follow the continuous \
        baseline and check for smooth bends at both outer ends.",
        Bypass::<Box<dyn Node>>::new_around(
            vec![Box::new(Empty)],
            Box::new(Debug::new(5, 10, 1)),
            vec![Box::new(Empty)],
        ),
    );
    s.case(
        "nested",
        "Nested time suffix",
        "The highest rail skips everything. The shorter rail skips minutes and seconds. Each \
        colon goes with its digits. Reach zone after hour alone, never directly from date.",
        Bypass::<Box<dyn Node>>::new_around(
            vec![Box::new(rule("weekday"))],
            Box::new(rule("date")),
            vec![
                Box::new(seq!(
                    rule("hour"),
                    Bypass::new_prefix(
                        seq!(term(":"), rule("minute")),
                        vec![seq!(term(":"), rule("second"))]
                    )
                )),
                Box::new(rule("zone")),
            ],
        ),
    );
    s.case(
        "return",
        "Reverse bypass",
        "Follow the loop from the right. Arrows above the separator point left. Skip the group \
        or read before separator after with either or both outer words omitted.",
        Repeat::new(
            term("item"),
            Bypass::new_around(vec![term("after")], term("separator"), vec![term("before")]),
        ),
    );
    s
}

pub fn choice() -> Section {
    let mut s = Section::new("choice", "Choice");
    s.compare(
        "empty",
        "No alternatives or one Empty",
        "Both diagrams show a single line between the same endpoints. Neither needs a bend.",
        Choice::<Empty>::default(),
        choice!(Empty),
    );
    s.case(
        "pair",
        "Two empty alternatives",
        "Trace a straight path and a curved path beneath it. The two lower corners meet \
        smoothly.",
        choice!(Empty, Empty),
    );
    s.case(
        "lower",
        "Empty first alternative",
        "The straight path skips the box. Both lower curves meet it near the top.",
        choice!(Empty, Debug::new(5, 25, 10)),
    );
    s.case(
        "offset",
        "Unequal entry heights",
        "The narrow top box sits left of the exit bend. The lower entrance and exit meet the \
        wide box close to its bottom.",
        choice!(Debug::new(15, 40, 10), Debug::new(25, 30, 20)),
    );
    s.case(
        "four",
        "Four narrow alternatives",
        "Count four routes. Check each gap between adjacent boxes and follow every right edge \
        to the same exit.",
        choice!(
            Debug::new(10, 15, 10),
            Debug::new(10, 15, 5),
            Debug::new(20, 35, 22),
            Debug::new(10, 15, 10)
        ),
    );
    s.case(
        "three",
        "Two branches below an empty route",
        "Start on the clear top rail. Either stay there or descend to exactly one of the two \
        thin boxes.",
        choice!(Empty, Debug::new(5, 20, 10), Debug::new(25, 35, 5)),
    );
    s.case(
        "last",
        "Empty last alternative",
        "Follow the lowest curve to skip both words. Neither word should be reachable from the \
        other.",
        choice!(term("one"), term("two"), Empty),
    );
    s
}

pub fn multichoice() -> Section {
    let mut s = Section::new("multichoice", "MultiChoice");
    s.case(
        "colors",
        "One color per route",
        "Reach red and blue via the left column or green via the upper rail. Both left exits \
        pass under green. No route should visit two colors.",
        MultiChoice::new(vec![vec![term("red"), term("blue")], vec![term("green")]]),
    );
    s.compare(
        "empty",
        "No columns",
        "Compare the empty MultiChoice above with an empty Choice below. The circles and \
        straight rails should coincide.",
        MultiChoice::<Empty>::default(),
        Choice::<Empty>::default(),
    );
    s.compare(
        "single",
        "One column",
        "Compare the single column above with Choice below. Both lower branches, both boxes \
        and the straight route should match.",
        MultiChoice::new(vec![nodes![
            Empty,
            Debug::new(5, 20, 10),
            Debug::new(25, 35, 5),
        ]]),
        choice!(Empty, Debug::new(5, 20, 10), Debug::new(25, 35, 5)),
    );
    s.case(
        "balanced",
        "Two pairs",
        "Trace both left exits down to the lower rail and both right entries from above. Each \
        route passes through just one box.",
        MultiChoice::new(vec![
            vec![Debug::new(15, 40, 10), Debug::new(25, 30, 20)],
            vec![Debug::new(20, 35, 15), Debug::new(10, 25, 10)],
        ]),
    );
    s.case(
        "ragged",
        "Three, one and two rows",
        "From the top rail, turn down to the lone middle box or continue right. The middle \
        exit joins the bottom rail without touching the last column.",
        MultiChoice::new(vec![
            vec![
                Debug::new(10, 15, 10),
                Debug::new(10, 15, 5),
                Debug::new(20, 35, 22),
            ],
            vec![Debug::new(30, 45, 20)],
            vec![Debug::new(8, 20, 12), Debug::new(25, 30, 8)],
        ]),
    );
    s.case(
        "empty-rows",
        "Empty alternatives",
        "Trace two routes that avoid the boxes, one above the first box and one below the \
        second. Both must reach the exit.",
        MultiChoice::new(vec![
            nodes![Empty, Debug::new(5, 20, 10)],
            nodes![Debug::new(25, 35, 5), Empty],
        ]),
    );
    s.case(
        "widths",
        "Short top rows",
        "Both top boxes need extra rail on their right. Follow each extension to its own \
        column exit without crossing into the next column.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 12), Debug::new(12, 30, 120)],
            vec![Debug::new(12, 30, 20), Debug::new(12, 30, 75)],
        ]),
    );
    s.case(
        "nested",
        "Four kinds of branch",
        "Trace the two-box sequence and optional box on the left. On the right distinguish the \
        stack, which visits both boxes, from the choice, which visits one.",
        MultiChoice::new(vec![
            nodes![
                seq!(Debug::new(20, 30, 10), Debug::new(30, 50, 70)),
                Optional::new(Debug::new(30, 50, 50))
            ],
            nodes![
                stack!(Debug::new(10, 15, 10), Debug::new(20, 35, 22)),
                choice!(Debug::new(10, 25, 20), Debug::new(18, 35, 20))
            ],
        ]),
    );
    s.case(
        "middle",
        "Three routes in the middle",
        "Follow all three middle exits down to the same lower rail. The two neighboring \
        columns each have only two routes.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 45), Debug::new(12, 30, 45)],
            vec![
                Debug::new(12, 30, 55),
                Debug::new(12, 30, 55),
                Debug::new(12, 30, 55),
            ],
            vec![Debug::new(12, 30, 45), Debug::new(12, 30, 45)],
        ]),
    );
    s.case(
        "row",
        "Four single alternatives",
        "Each box has its own entrance. The first three exits turn down. The last goes \
        straight to the end.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 40)],
            vec![Debug::new(12, 30, 35)],
            vec![Debug::new(12, 30, 65)],
            vec![Debug::new(12, 30, 45)],
        ]),
    );
    s.compare(
        "missing",
        "Empty middle column",
        "The upper diagram includes an empty column between two populated ones. Compare it \
        with the lower diagram. There should be no extra gap or unused junction.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 40), Debug::new(18, 40, 30)],
            vec![],
            vec![Debug::new(10, 25, 55), Debug::new(15, 35, 25)],
        ]),
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 40), Debug::new(18, 40, 30)],
            vec![Debug::new(10, 25, 55), Debug::new(15, 35, 25)],
        ]),
    );
    s.case(
        "deep",
        "Deep later columns",
        "Follow the first exit down past all five later boxes. The long lower rail must stay \
        below both tall columns.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 35)],
            vec![Debug::new(8, 70, 50), Debug::new(45, 90, 35)],
            vec![
                Debug::new(16, 35, 40),
                Debug::new(28, 70, 60),
                Debug::new(12, 30, 30),
            ],
        ]),
    );
    s.case(
        "shallow",
        "Short final column",
        "The lone right box sits just below the main rail. Trace the lowest left branch \
        under the short column and back up to the exit.",
        MultiChoice::new(vec![
            vec![
                Debug::new(10, 35, 35),
                Debug::new(40, 85, 50),
                Debug::new(12, 30, 25),
                Debug::new(30, 60, 45),
            ],
            vec![Debug::new(12, 30, 60)],
        ]),
    );
    s.case(
        "offset",
        "Lowered final entry",
        "The top right box sits below the exit level. Its rail must turn up smoothly and meet \
        the exit without doubling back.",
        MultiChoice::new(vec![
            vec![Debug::new(28, 60, 55), Debug::new(12, 35, 40)],
            vec![Debug::new(5, 20, 65), Debug::new(12, 30, 45)],
            vec![Debug::new(5, 20, 50), Debug::new(14, 35, 70)],
        ]),
    );
    s.case(
        "wide",
        "Wide middle column",
        "Check that the long upper and lower rails stay clear of both wide boxes. The lower \
        middle box needs extra rail on the right before its exit turns down.",
        MultiChoice::new(vec![
            vec![Debug::new(12, 30, 25), Debug::new(15, 35, 35)],
            vec![Debug::new(20, 45, 150), Debug::new(8, 25, 120)],
            vec![Debug::new(12, 30, 30), Debug::new(18, 45, 20)],
        ]),
    );
    s.case(
        "high",
        "High entries in later columns",
        "The upper rail clears the tops of both tall boxes. Check the last box in particular. \
        Its exit should rise to the end circle.",
        MultiChoice::new(vec![
            vec![Debug::new(10, 30, 45), Debug::new(20, 45, 30)],
            vec![Debug::new(45, 80, 55), Debug::new(35, 70, 35)],
            vec![Debug::new(50, 95, 65)],
        ]),
    );
    s.case(
        "many",
        "Four uneven columns",
        "Count two, one, three and two alternatives from left to right. Trace the lowest row \
        in each column to the exit without entering another box.",
        MultiChoice::new(vec![
            vec![Debug::new(8, 25, 25), Debug::new(18, 45, 40)],
            vec![Debug::new(15, 35, 80)],
            vec![
                Debug::new(10, 30, 35),
                Debug::new(25, 60, 45),
                Debug::new(12, 30, 30),
            ],
            vec![Debug::new(22, 55, 70), Debug::new(8, 25, 20)],
        ]),
    );
    s
}

pub fn repeat() -> Section {
    let mut s = Section::new("repeat", "Repeat");
    s.case(
        "comma",
        "Comma-separated list",
        "Go through Foo, loop back through the comma and visit Foo again. A straight exit \
        after the first Foo skips the comma.",
        Repeat::new(rule("Foo"), term(",")),
    );
    s.case(
        "empty",
        "Two empty children",
        "The loop closes underneath the straight path. Check for a smooth rounded bottom with \
        no loose ends.",
        Repeat::new(Empty, Empty),
    );
    s.case(
        "offset",
        "Different depths",
        "The lower box extends farther right than the upper one. The loop clears the bottom of \
        the first box and the top of the second.",
        Repeat::new(Debug::new(20, 30, 10), Debug::new(30, 50, 20)),
    );
    s.case(
        "small",
        "Short loop",
        "The two tight turns clear the corners of both boxes. Check the short rail to the \
        right of the upper box.",
        Repeat::new(Debug::new(5, 15, 10), Debug::new(5, 15, 20)),
    );
    s.compare(
        "width",
        "Unequal comments",
        "The short return comment above sits on the right. The short forward comment below \
        sits on the left. The longer text determines each loop’s width.",
        Repeat::new(
            comment("<-- this is longer -->"),
            comment("this is shorter"),
        ),
        Repeat::new(
            comment("this is shorter"),
            comment("<-- this is longer -->"),
        ),
    );
    s.case(
        "label",
        "Framed separator",
        "The return frame clears Foo. Follow the rail from right to left below the caption and \
        through the comma.",
        Repeat::new(
            rule("Foo"),
            LabeledBox::new(term(","), comment("A comment that runs long")),
        ),
    );
    s.compare(
        "zero",
        "Two ways to repeat zero times",
        "Skip item along the upper arch in the first diagram and straight across in the \
        second. The first visits item going right, the second going left.",
        Optional::new(Repeat::new(term("item"), Empty)),
        Repeat::new(Empty, term("item")),
    );
    s
}

pub fn stack() -> Section {
    let mut s = Section::new("stack", "Stack");
    s.compare(
        "single",
        "Single row",
        "Compare the singleton stack above to the bare token below. Check especially for a gap \
        or extra padding before the end circle.",
        stack!(term("one")),
        term("one"),
    );
    s.compare(
        "empty",
        "No rows or one Empty",
        "Both versions have a short uninterrupted rail and no return loop.",
        Stack::<Empty>::default(),
        stack!(Empty),
    );
    s.case(
        "two",
        "Two empty rows",
        "Follow the path down in an S bend, then back up on the outside right. The two \
        right-hand turns must stay distinct.",
        stack!(Empty, Empty),
    );
    s.case(
        "first",
        "Empty first row",
        "Follow the upper turn into the left edge of the lower box. Its right edge should lead \
        back up to the end circle.",
        stack!(Empty, Debug::new(5, 25, 10)),
    );
    let narrow = || stack!(Empty, Debug::new(5, 25, 4));
    s.compare(
        "narrow",
        "Connector overshoot",
        "The incoming bend must stop at the left edge of the four-unit box. In the 6× view \
        below, the box is transparent. A black line across its interior means the connector \
        overshot.",
        narrow(),
        Scale::new(narrow(), 6.0),
    );
    s.case(
        "offset",
        "Different entry heights",
        "The first box connects near its top and the second near its bottom. The middle return \
        stays clear of both.",
        stack!(Debug::new(15, 40, 10), Debug::new(25, 30, 20)),
    );
    s.case(
        "sequence",
        "Wide third row",
        "Read one box on each of the first two rows, two on the third and one on the last. The \
        final upward rail clears the widest row.",
        stack!(
            Debug::new(10, 15, 10),
            Debug::new(10, 15, 5),
            seq!(Debug::new(20, 30, 50), Debug::new(20, 35, 22)),
            Debug::new(10, 15, 10)
        ),
    );
    s.standalone(
        "adjacent",
        "Nearly equal row widths",
        "At 2× the rows are 100 and 101 units wide before scaling. On the right, look for \
        distinct downward and upward rails with space between their arrowheads.",
        Scale::new(
            Stack::new(vec![
                Alignment::new(term("first"), 100, 140, HAlign::Start, VAlign::Top, true),
                Alignment::new(term("second"), 101, 22, HAlign::Start, VAlign::Top, true),
            ]),
            2.0,
        ),
    );
    s
}

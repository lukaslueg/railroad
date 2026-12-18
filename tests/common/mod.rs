use railroad::{End, Node, Sequence, Start, Terminal};

#[allow(dead_code)]
pub fn boxed<N>(node: N) -> Box<dyn Node>
where
    N: Node + 'static,
{
    Box::new(node)
}

#[allow(dead_code)]
pub fn basic_sequence() -> Sequence<Box<dyn Node>> {
    Sequence::new(vec![
        boxed(Start),
        boxed(Terminal::new("BEGIN".to_owned())),
        boxed(End),
    ])
}

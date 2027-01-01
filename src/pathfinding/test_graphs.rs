#[derive(Debug, PartialEq, Eq, Hash)]
pub struct NonCloneNode(pub usize);

pub fn empty(_: &char) -> Vec<(char, usize)> {
    vec![]
}

pub fn shortcut(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('B', 3), ('C', 10)],
        'B' => vec![('C', 4)],
        _ => vec![],
    }
}

pub fn cycle(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('B', 1)],
        'B' => vec![('A', 1), ('C', 2)],
        _ => vec![],
    }
}

pub fn infinite_line(&n: &usize) -> Vec<(usize, usize)> {
    vec![(n + 1, 1)]
}

pub fn dead_end(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('B', 1)],
        _ => vec![],
    }
}

pub fn relax_seen(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('C', 10), ('B', 1)],
        'B' => vec![('C', 2)],
        'C' => vec![('D', 1)],
        _ => vec![],
    }
}

pub fn multi_goal(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('B', 5), ('C', 2)],
        'C' => vec![('D', 1)],
        _ => vec![],
    }
}

pub fn zero_cost_edges(node: &char) -> Vec<(char, usize)> {
    match node {
        'A' => vec![('B', 0), ('C', 1)],
        'B' => vec![('C', 0), ('A', 0)],
        'C' => vec![('D', 2)],
        _ => vec![],
    }
}

pub fn non_clone_line(node: &NonCloneNode) -> Vec<(NonCloneNode, usize)> {
    if node.0 < 3 {
        vec![(NonCloneNode(node.0 + 1), 2)]
    } else {
        vec![]
    }
}

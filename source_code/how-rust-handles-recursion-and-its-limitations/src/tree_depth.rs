/// A minimal binary tree node.
pub struct Node {
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

/// Iterative drop prevents stack overflow when freeing deeply nested trees.
impl Drop for Node {
    fn drop(&mut self) {
        let mut stack = Vec::new();
        if let Some(left) = self.left.take() {
            stack.push(left);
        }
        if let Some(right) = self.right.take() {
            stack.push(right);
        }
        while let Some(mut node) = stack.pop() {
            if let Some(left) = node.left.take() {
                stack.push(left);
            }
            if let Some(right) = node.right.take() {
                stack.push(right);
            }
        }
    }
}

impl Node {
    pub fn leaf() -> Self {
        Node { left: None, right: None }
    }

    /// Build a degenerate (left-only) tree of a given depth.
    pub fn left_chain(depth: usize) -> Option<Box<Node>> {
        let mut root: Option<Box<Node>> = None;
        for _ in 0..depth {
            root = Some(Box::new(Node {
                left: root,
                right: None,
            }));
        }
        root
    }

    /// Build a balanced binary tree of a given depth.
    pub fn balanced(depth: usize) -> Option<Box<Node>> {
        if depth == 0 {
            return None;
        }
        Some(Box::new(Node {
            left: Node::balanced(depth - 1),
            right: Node::balanced(depth - 1),
        }))
    }
}

// ── Recursive version ────────────────────────────────────────────────

/// Compute the maximum depth of a binary tree using recursion.
pub fn tree_depth_recursive(node: &Option<Box<Node>>) -> usize {
    match node {
        None => 0,
        Some(n) => {
            let ld = tree_depth_recursive(&n.left);
            let rd = tree_depth_recursive(&n.right);
            1 + ld.max(rd)
        }
    }
}

// ── Iterative version (explicit stack) ───────────────────────────────

/// Compute the maximum depth without recursion.
/// Uses a `Vec` as an explicit stack, so depth is limited only by heap memory.
pub fn tree_depth_iterative(root: &Option<Box<Node>>) -> usize {
    let mut max_depth: usize = 0;
    // Stack entries: (node reference, current depth)
    let mut stack: Vec<(&Node, usize)> = Vec::new();

    if let Some(ref node) = root {
        stack.push((node, 1));
    }

    while let Some((node, depth)) = stack.pop() {
        max_depth = max_depth.max(depth);

        if let Some(ref left) = node.left {
            stack.push((left, depth + 1));
        }
        if let Some(ref right) = node.right {
            stack.push((right, depth + 1));
        }
    }

    max_depth
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_tree() {
        let tree: Option<Box<Node>> = None;
        assert_eq!(tree_depth_recursive(&tree), 0);
        assert_eq!(tree_depth_iterative(&tree), 0);
    }

    #[test]
    fn test_single_node() {
        let tree = Some(Box::new(Node::leaf()));
        assert_eq!(tree_depth_recursive(&tree), 1);
        assert_eq!(tree_depth_iterative(&tree), 1);
    }

    #[test]
    fn test_balanced_tree() {
        let tree = Node::balanced(5);
        assert_eq!(tree_depth_recursive(&tree), 5);
        assert_eq!(tree_depth_iterative(&tree), 5);
    }

    #[test]
    fn test_degenerate_tree() {
        let tree = Node::left_chain(1000);
        assert_eq!(tree_depth_recursive(&tree), 1000);
        assert_eq!(tree_depth_iterative(&tree), 1000);
    }

    #[test]
    fn test_both_agree_on_various_shapes() {
        for depth in 0..=15 {
            let balanced = Node::balanced(depth);
            assert_eq!(
                tree_depth_recursive(&balanced),
                tree_depth_iterative(&balanced),
                "mismatch on balanced tree depth {depth}"
            );

            let chain = Node::left_chain(depth);
            assert_eq!(
                tree_depth_recursive(&chain),
                tree_depth_iterative(&chain),
                "mismatch on chain depth {depth}"
            );
        }
    }

    #[test]
    fn test_deep_chain_iterative_only() {
        // A chain deep enough to risk stack overflow with recursion
        // but safe with the iterative approach.
        let tree = Node::left_chain(200_000);
        assert_eq!(tree_depth_iterative(&tree), 200_000);
    }
}

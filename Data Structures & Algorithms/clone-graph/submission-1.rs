use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

impl Solution {
    pub fn clone_graph(node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<Node>>> {
        let mut clones = HashMap::new();

        Self::dfs(node, &mut clones)
    }

    fn dfs(
        node: Option<Rc<RefCell<Node>>>,
        clones: &mut HashMap<i32, Rc<RefCell<Node>>>,
    ) -> Option<Rc<RefCell<Node>>> {
        let node = node?;

        let val = node.borrow().val;

        if let Some(clone) = clones.get(&val) {
            return Some(Rc::clone(clone));
        }

        // Create clone
        let new_node = Rc::new(RefCell::new(Node {
            val,
            neighbors: vec![],
        }));

        // Save clone before exploring neighbors
        clones.insert(val, Rc::clone(&new_node));

        // Clone neighbors
        let neighbors = node.borrow().neighbors.clone();

        for neighbor in neighbors {
            let cloned_neighbor = Self::dfs(Some(neighbor), clones);

            if let Some(cloned_neighbor) = cloned_neighbor {
                new_node.borrow_mut().neighbors.push(cloned_neighbor);
            }
        }

        Some(new_node)
    }
}

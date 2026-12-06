use crate::util::pathfinding::traits::PathfindingCache;
use std::collections::HashMap;
use std::hash::Hash;

/// Cache used to calculate the cost to travel to all nodes from the starting point
#[derive(Debug)]
pub struct AllCostCache<Node>
where
    Node: Eq + Hash,
{
    visited: HashMap<Node, u64>,
}

impl<Node> AllCostCache<Node>
where
    Node: Eq + Hash,
{
    pub fn new(start: Node) -> Self {
        let mut visited = HashMap::new();
        visited.insert(start, 0);
        Self { visited }
    }
    pub fn cost_to(&self, node: Node) -> Option<&u64> {
        self.visited.get(&node)
    }
}
impl<Node> PathfindingCache for AllCostCache<Node>
where
    Node: Eq + Hash,
{
    type Node = Node;

    fn visit(&mut self, cost: u64, to: Self::Node, _: Self::Node) -> bool {
        let prev_cost = self.visited.entry(to).or_insert(u64::MAX);
        if *prev_cost > cost {
            *prev_cost = cost;
            true
        } else {
            false
        }
    }
    fn finalise_path(&mut self, _: u64, _: Self::Node) {}
    fn final_cost(&self) -> Option<u64> {
        None
    }

    fn should_search_all_ends(&self) -> bool {
        true
    }
}

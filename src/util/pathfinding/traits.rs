/// Pathfinding queue that provides the ordering to explore nodes in.
pub trait PathfindingQueue {
    /// The Node type used to index the map.
    type Node;

    /// Add a node to the queue to be explored.
    /// Callers should only add nodes that need to be explored since this does no filtering.
    fn push(&mut self, cost: u64, to: Self::Node);
    /// Get the next node to explore.
    fn pop(&mut self) -> Option<(u64, Self::Node)>;
}

/// The cache to keep track of what has been visited and the cost of/path(s) to each node.
/// Ultimately this is what pathfinding returns, and thus what useful value it yields is up to each implementation.
pub trait PathfindingCache {
    /// The Node type used to index the map.
    type Node;

    /// Mark the `to` node as visited from the `from` node with the specified cost from the origin.
    /// Returns a boolean to indicate whether the node should be added to the search queue.
    fn visit(&mut self, cost: u64, to: Self::Node, from: Self::Node) -> bool;

    /// Mark the `node` as the end point of the search. May be called several times depending on
    /// the configuration if more than one end goal or path to it/them exist.
    fn finalise_path(&mut self, cost: u64, node: Self::Node);
    /// The final cost of reaching the end goal. Used to terminate the search if `should_search_all_ends`
    /// returns true and a shorter path is not found.
    fn final_cost(&self) -> Option<u64>;

    /// Should the pathfinder continue to search the remaining nodes with lower than `final_cost` costs
    /// after a goal was reached. Used for when you want to find all the paths to the goal.
    fn should_search_all_ends(&self) -> bool;
}

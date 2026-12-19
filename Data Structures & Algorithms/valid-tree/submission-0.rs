impl Solution {
    pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
        let n = n as usize;

        if edges.len() != n - 1 {
            return false;
        }

        let mut graph = vec![vec![]; n];

        for edge in edges {
            let a = edge[0] as usize;
            let b = edge[1] as usize;

            graph[a].push(b);
            graph[b].push(a);
        }

        let mut visited = vec![false; n];

        fn dfs(node: usize, graph: &Vec<Vec<usize>>,
               visited: &mut Vec<bool>) {
            if visited[node] {
                return;
            }

            visited[node] = true;

            for &neighbor in &graph[node] {
                dfs(neighbor, graph, visited);
            }
        }

        dfs(0, &graph, &mut visited);

        visited.iter().all(|&v| v)
    }
}
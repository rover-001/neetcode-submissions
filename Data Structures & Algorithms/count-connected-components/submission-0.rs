impl Solution {
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        let n = n as usize;

        let mut graph = vec![vec![]; n];
        let mut visited = vec![false; n];
        let mut count = 0;

        for edge in edges {
            let u = edge[0] as usize;
            let v = edge[1] as usize;

            graph[u].push(v);
            graph[v].push(u);
        }

        for i in 0..n {
            if !visited[i] {
                count += 1;
                Self::dfs(i, &graph, &mut visited);
            }
        }

        count
    }

    fn dfs(node: usize, graph: &[Vec<usize>], visited: &mut [bool]) {
        visited[node] = true;

        for &neighbor in &graph[node] {
            if !visited[neighbor] {
                Self::dfs(neighbor, graph, visited);
            }
        }
    }
}

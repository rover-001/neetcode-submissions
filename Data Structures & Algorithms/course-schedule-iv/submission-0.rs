use std::collections::VecDeque;

impl Solution {
    pub fn check_if_prerequisite(
        num_courses: i32,
        prerequisites: Vec<Vec<i32>>,
        queries: Vec<Vec<i32>>
    ) -> Vec<bool> {
        let n = num_courses as usize;

        let mut graph = vec![vec![]; n];
        let mut indegree = vec![0; n];
        let mut reachable = vec![vec![false; n]; n];

        for pair in prerequisites {
            let a = pair[0] as usize;
            let b = pair[1] as usize;

            graph[a].push(b);
            indegree[b] += 1;
        }

        let mut queue = VecDeque::new();

        for i in 0..n {
            if indegree[i] == 0 {
                queue.push_back(i);
            }
        }

        while let Some(course) = queue.pop_front() {
            for &next in &graph[course] {
                reachable[course][next] = true;

                for i in 0..n {
                    if reachable[i][course] {
                        reachable[i][next] = true;
                    }
                }

                indegree[next] -= 1;

                if indegree[next] == 0 {
                    queue.push_back(next);
                }
            }
        }

        let mut result = Vec::new();

        for query in queries {
            let u = query[0] as usize;
            let v = query[1] as usize;

            result.push(reachable[u][v]);
        }

        result
    }
}

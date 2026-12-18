use std::collections::VecDeque;

impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let n = num_courses as usize;
        let mut graph = vec![Vec::new(); n];
        let mut indegree = vec![0; n];

        for pair in prerequisites {
            let course = pair[0] as usize;
            let prerequisite = pair[1] as usize;

            graph[prerequisite].push(course);
            indegree[course] += 1;
        }

        let mut queue = VecDeque::new();
        for course in 0..n {
            if indegree[course] == 0 {
                queue.push_back(course);
            }
        }

        let mut order = Vec::with_capacity(n);

        while let Some(course) = queue.pop_front() {
            order.push(course as i32);

            for &next in &graph[course] {
                indegree[next] -= 1;
                if indegree[next] == 0 {
                    queue.push_back(next);
                }
            }
        }

        if order.len() == n {
            order
        } else {
            Vec::new()
        }
    }
}
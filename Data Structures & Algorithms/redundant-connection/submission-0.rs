impl Solution {
    pub fn find_redundant_connection(
        edges: Vec<Vec<i32>>
    ) -> Vec<i32> {
        let n = edges.len();

        let mut parent: Vec<usize> = (0..=n).collect();
        let mut size = vec![1; n + 1];

        for edge in edges {
            let u = edge[0] as usize;
            let v = edge[1] as usize;

            if !Self::union(u, v, &mut parent, &mut size) {
                return edge;
            }
        }

        vec![]
    }

    fn find(x: usize, parent: &mut [usize]) -> usize {
        if parent[x] != x {
            parent[x] = Self::find(parent[x], parent);
        }

        parent[x]
    }

    fn union(
        a: usize,
        b: usize,
        parent: &mut [usize],
        size: &mut [usize],
    ) -> bool {
        let root_a = Self::find(a, parent);
        let root_b = Self::find(b, parent);

        if root_a == root_b {
            return false;
        }

        if size[root_a] < size[root_b] {
            parent[root_a] = root_b;
            size[root_b] += size[root_a];
        } else {
            parent[root_b] = root_a;
            size[root_a] += size[root_b];
        }

        true
    }
}
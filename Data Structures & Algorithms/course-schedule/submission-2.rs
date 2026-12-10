
impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;

        let mut pre_map = vec![vec![]; n];
        for pair in &prerequisites {
            pre_map[pair[0] as usize].push(pair[1] as usize);
        }

        let mut visting = vec![false; n];

        fn dfs(crs: usize, pre_map: &mut Vec<Vec<usize>>, visiting: &mut Vec<bool>) -> bool{
            if visiting[crs] {
                return false;
            }

            visiting[crs] = true;
            let prereqs = pre_map[crs].clone();

            for pre in prereqs {
                if !dfs(pre, pre_map, visiting){
                    return false;
                }
            }

            visiting[crs] = false;
            pre_map[crs].clear();
            true
        }

        for c in 0..n {
            if !dfs(c, &mut pre_map, &mut visting) {
                return false;
            }
        }

        true
    }
}

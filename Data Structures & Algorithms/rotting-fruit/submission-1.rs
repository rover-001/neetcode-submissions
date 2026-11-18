use std::collections::VecDeque;

impl Solution {
  pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        let rows = grid.len();
        let cols = grid[0].len();

        let mut queue = VecDeque::new();
        let mut fresh = 0;

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == 2 {
                    queue.push_back((r, c));
                } else if grid[r][c] == 1 {
                    fresh += 1;
                }
            }
        }

        let mut minutes = 0;
        // Multi-source BFS
                while !queue.is_empty() && fresh > 0 {
                    let size = queue.len();

                    for _ in 0..size {
                        let (r, c) = queue.pop_front().unwrap();

                        // Up
                        if r > 0 && grid[r - 1][c] == 1 {
                            grid[r - 1][c] = 2;
                            fresh -= 1;
                            queue.push_back((r - 1, c));
                        }

                        // Down
                        if r + 1 < rows && grid[r + 1][c] == 1 {
                            grid[r + 1][c] = 2;
                            fresh -= 1;
                            queue.push_back((r + 1, c));
                        }

                        // Left
                        if c > 0 && grid[r][c - 1] == 1 {
                            grid[r][c - 1] = 2;
                            fresh -= 1;
                            queue.push_back((r, c - 1));
                        }

                        // Right
                        if c + 1 < cols && grid[r][c + 1] == 1 {
                            grid[r][c + 1] = 2;
                            fresh -= 1;
                            queue.push_back((r, c + 1));
                        }
                    }

                    minutes += 1;
                }

                if fresh == 0 {
                    minutes
                } else {
                    -1
                }
            }
    }

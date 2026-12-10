use std::collections::{BTreeSet, VecDeque};

type Edge = (usize, usize);

fn closure(n: usize, edges: &[Edge]) -> Result<BTreeSet<Edge>, &'static str> {
    let mut neighbors = vec![Vec::new(); n];
    for &(a, b) in edges {
        if a >= n || b >= n { return Err("invalid vertex"); }
        neighbors[a].push(b);
    }
    let mut reachable = BTreeSet::new();
    for source in 0..n {
        let mut seen = vec![false; n];
        let mut todo = VecDeque::from([source]);
        seen[source] = true;
        while let Some(vertex) = todo.pop_front() {
            reachable.insert((source, vertex));
            for &next in &neighbors[vertex] {
                if !seen[next] {
                    seen[next] = true;
                    todo.push_back(next);
                }
            }
        }
    }
    Ok(reachable)
}

fn main() {
    let got = closure(4, &[(0, 1), (1, 2), (2, 1)]).unwrap();
    println!("ordered pairs: {}", got.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix_oracle(n: usize, edges: &[Edge]) -> BTreeSet<Edge> {
        let mut m = vec![vec![false; n]; n];
        for (a, row) in m.iter_mut().enumerate() { row[a] = true; }
        for &(a, b) in edges { m[a][b] = true; }
        for k in 0..n {
            for a in 0..n {
                for b in 0..n {
                    m[a][b] = m[a][b] || (m[a][k] && m[k][b]);
                }
            }
        }
        m.iter().enumerate().flat_map(|(a, row)| {
            row.iter().enumerate().filter_map(move |(b, &ok)| ok.then_some((a, b)))
        }).collect()
    }

    #[test]
    fn every_three_vertex_graph() {
        let pairs: Vec<_> = (0..3).flat_map(|a| (0..3).map(move |b| (a, b))).collect();
        for mask in 0_usize..512 {
            let edges: Vec<_> = pairs.iter().enumerate()
                .filter_map(|(i, &e)| ((mask >> i) & 1 != 0).then_some(e)).collect();
            let got = closure(3, &edges).unwrap();
            assert_eq!(got, matrix_oracle(3, &edges));
            assert!(edges.iter().all(|e| got.contains(e)));
            for &(a, b) in &got {
                for &(x, c) in &got {
                    if b == x { assert!(got.contains(&(a, c))); }
                }
            }
        }
    }

    #[test]
    fn empty_and_invalid() {
        assert!(closure(0, &[]).unwrap().is_empty());
        assert_eq!(closure(3, &[(3, 0)]), Err("invalid vertex"));
    }
}

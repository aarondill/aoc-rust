use std::collections::{HashMap, HashSet};
use std::iter;

use itertools::Itertools;
use petgraph::algo::spfa;
use petgraph::graph::UnGraph;

type Input = UnGraph<u64, ()>;
#[aoc_generator(day6)]
fn parse(input: &str) -> Input {
    let mut name_node = HashMap::new();
    let mut graph: Input = Input::default();
    for line in input.lines() {
        let (a, conn) = line.split_once('-').unwrap();
        let a: u64 = a.parse().expect("invalid number");
        for b in conn.split(',') {
            let b: u64 = b.parse().expect("invalid number");
            let a = *name_node.entry(a).or_insert_with_key(|a| graph.add_node(a.to_owned()));
            let b = *name_node.entry(b).or_insert_with_key(|b| graph.add_node(b.to_owned()));
            graph.add_edge(a, b, ());
        }
    }
    graph
}

#[aoc(day6, part1)]
fn part1(graph: &Input) -> u64 {
    assert_ne!(graph.node_count() % 2, 0, "grid can't be even!");
    // Find corners by degree=2
    let corners =
        graph.node_indices().filter(|&i| graph.neighbors(i).count() == 2).collect::<Vec<_>>();

    let c = *corners.first().expect("no corners");
    // Find two nearest corners
    let res = spfa(graph, c, |_| 1).expect("no neg weight cycles");
    let closest = corners
        .iter()
        .skip(1) // skip self.
        .cloned()
        .sorted_by_key(|i| res.distances[i.index()])
        .take(2)
        .collect_array::<2>()
        .unwrap();
    let target_distance = res.distances[closest[0].index()] / 2;

    // Find all nodes in middle of edges, distance d/2 from each corner
    let mut middles = closest
        .iter()
        .map(|&corner| {
            iter::successors(Some(corner), |mid| res.predecessors[mid.index()])
                .nth(target_distance)
                .expect("must be a middle")
        })
        .collect::<Vec<_>>();
    // Find point halfway between furthest corner and closest[0]
    let furthest = *corners
        .iter()
        .filter(|&c| *c != corners[0] && !closest.contains(c))
        .next()
        .expect("there's 4 corners");
    let res = spfa(graph, furthest, |_| 1).expect("no neg weight cycles");
    let mid3 = iter::successors(Some(closest[0]), |mid| res.predecessors[mid.index()])
        .nth(target_distance)
        .expect("must be a middle");
    middles.push(mid3);
    let middles = middles;

    // Find the center node equidistant from all middle edge nodes
    let mut possibles = graph.node_indices().collect::<HashSet<_>>();
    for mid in middles {
        let res = spfa(graph, mid, |_| 1).expect("no neg weight cycles");
        possibles.retain(|i| res.distances[i.index()] == target_distance);
    }
    assert_eq!(possibles.len(), 1);

    let r = possibles.into_iter().next().expect("must be a possible answer");
    graph[r].clone()
}

// #[aoc(day6, part2)]
// fn part2(input: &Input) -> u64 {
//     todo!("part 2 is not implemented yet")
// }

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), 6);
    }
    // #[test]
    // fn part2() {
    //     assert_eq!(super::part2(&parse(INPUT)), _);
    // }
}

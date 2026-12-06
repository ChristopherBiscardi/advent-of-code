use std::collections::{BTreeMap, BTreeSet, VecDeque};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{digit1, line_ending},
    combinator::opt,
    multi::{fold_many0, separated_list1},
    sequence::{separated_pair, terminated},
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, nodes) = nodes(input).unwrap();

    // count every node in the edges, excluding the corners
    let edge_count = nodes
        .iter()
        .filter(|(_id, conns)| {
            // doesn't include corners
            conns.len() == 3
        })
        .count();
    // edge_count / 4 edges + 2 corner nodes == edge length
    let edge_length = edge_count / 4 + 2;
    println!("edge_count {edge_length}");

    //    while nodes.
    let corners = nodes
        .iter()
        .filter_map(|(id, conns)| {
            if conns.len() == 2 { Some(id) } else { None }
        })
        .collect::<Vec<_>>();

    let center = corners
        .iter()
        .map(|corner| {
            let mut map =
                BTreeMap::<&str, usize>::default();
            let mut next = VecDeque::from([(**corner, 0)]);
            while let Some((next_id, distance)) =
                next.pop_front()
            {
                let next_distance = distance + 1;
                if next_distance >= edge_length {
                    continue;
                }
                let conns = nodes.get(next_id).unwrap();
                for conn in conns {
                    if map.get(conn).is_none() {
                        map.insert(conn, distance + 1);
                        next.push_back((
                            conn,
                            distance + 1,
                        ));
                    }
                }
            }

            map.iter()
                .filter(|v| {
                    v.1 == &(edge_length - 1)
                        && !corners.contains(&v.0)
                })
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>()
        })
        .reduce(|possible_centers, next_centers| {
            possible_centers
                .intersection(&next_centers)
                .copied()
                .collect()
        })
        .unwrap();

    assert!(center.len() == 1);
    Ok(center.iter().next().unwrap().to_string())
}

fn nodes(
    input: &str,
) -> IResult<&str, BTreeMap<&str, BTreeSet<&str>>> {
    fold_many0(
        terminated(node, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, BTreeSet<&str>>,
         (id, connections)| {
            for conn in connections {
                acc.entry(id)
                    .and_modify(|set| {
                        set.insert(conn);
                    })
                    .or_insert(BTreeSet::from([conn]));
                acc.entry(conn)
                    .and_modify(|set| {
                        set.insert(id);
                    })
                    .or_insert(BTreeSet::from([id]));
            }
            acc
        },
    )
    .parse(input)
}

fn node(input: &str) -> IResult<&str, (&str, Vec<&str>)> {
    separated_pair(
        digit1,
        tag("-"),
        separated_list1(tag(","), digit1),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("6", process(input)?);
        Ok(())
    }
}

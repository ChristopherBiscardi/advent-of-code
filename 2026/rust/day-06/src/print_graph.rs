use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Write,
};

use miette::IntoDiagnostic;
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
    let mut file =
        File::create("graph.dot").into_diagnostic()?;
    writeln!(
        file,
        r#"graph Grid {{
  1 [style=filled,fillcolor=red]
  2 [style=filled,fillcolor=green]
  3 [style=filled,fillcolor=blue]
  2026 [style=filled,fillcolor=magenta]"#
    )
    .into_diagnostic()?;
    for (id, conns) in &nodes {
        for conn in conns.iter() {
            writeln!(file, "  {id} -- {conn}")
                .into_diagnostic()?;
        }
    }
    writeln!(file, r#"}}"#).into_diagnostic()?;

    let edge_count = nodes
        .iter()
        .filter(|(_id, conns)| {
            // doesn't include corners
            conns.len() == 3
        })
        .count();

    println!("edge_count {}", (edge_count + 8) / 4);

    Ok("Not The Answer".to_string())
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

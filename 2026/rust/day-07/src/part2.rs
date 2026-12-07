use std::collections::BTreeMap;

use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::opt,
    multi::fold_many0,
    sequence::{preceded, separated_pair, terminated},
};
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (input, ops) = ops(input).unwrap();

    let result = recurse("X", &ops, None);
    Ok(format!("{},{}", result.x, result.y))
}

fn recurse(
    id: &str,
    ops: &BTreeMap<&str, Op>,
    last: Option<(&str, &Op)>,
) -> IVec2 {
    let op = match ops.get(id) {
        Some(op) => op,
        None => {
            let last = last.unwrap();
            let id_to_find = ops
                .iter()
                .find(|(id_p, op)| {
                    op == &last.1 && id_p != &&id
                })
                .unwrap()
                .0;
            info!(?id_to_find);
            ops.get(id_to_find).unwrap()
        }
    };
    info!(?id, ?last);

    let last = Some((id, op));
    match op {
        Op::At(ivec2) => *ivec2,
        Op::OffsetFrom(id, ivec2) => {
            recurse(id, ops, last) + ivec2
        }
        Op::Between(id_a, id_b) => {
            let a = recurse(id_a, ops, last);
            let b = recurse(id_b, ops, last);
            let diff = (b - a) / 2;
            a + diff
        }
    }
}

#[derive(Debug, PartialEq)]
enum Op<'a> {
    At(IVec2),
    OffsetFrom(&'a str, IVec2),
    Between(&'a str, &'a str),
}

fn ops(input: &str) -> IResult<&str, BTreeMap<&str, Op>> {
    fold_many0(
        terminated(instruction, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, Op>, (id, op)| {
            acc.insert(id, op);
            acc
        },
    )
    .parse(input)
}

fn instruction(input: &str) -> IResult<&str, (&str, Op)> {
    let (input, id) =
        terminated(alpha1, tag(" is ")).parse(input)?;
    let (input, op) = alt((
        preceded(tag("at "), ivec2).map(|pos| Op::At(pos)),
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(a, b)| Op::Between(a, b)),
        separated_pair(ivec2, tag(" from "), alpha1)
            .map(|(pos, id)| Op::OffsetFrom(id, pos)),
    ))
    .parse(input)?;

    Ok((input, (id, op)))
}

fn ivec2(input: &str) -> IResult<&str, IVec2> {
    separated_pair(complete::i32, tag(","), complete::i32)
        .map(|(a, b)| IVec2::new(a, b))
        .parse(input)
}

use std::collections::{BTreeSet, HashSet};

use glam::IVec2;
use itertools::Itertools;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::line_ending;
use nom::multi::{many0, many1};
use nom::sequence::preceded;
use nom::{IResult, Parser};
use nom_locate::{LocatedSpan, position};
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, output) =
        parse_input.parse(input.into()).unwrap();
    let points = output.iter().collect::<HashSet<&IVec2>>();

    let mut valid_rectangles = 0;

    for [a, b] in output.iter().array_combinations() {
        if !(a.x < b.x && a.y <= b.y) {
            continue;
        }
        let diff = b - a;
        let diff_rotated = IVec2::new(-diff.y, diff.x);
        //        info!(?a, ?b, ?diff, ?diff_rotated);
        let has_a_corner =
            points.contains(&(a + diff_rotated));
        let has_b_corner =
            points.contains(&(b + diff_rotated));
        if has_a_corner && has_b_corner {
            valid_rectangles += 1;
        }
    }

    Ok(valid_rectangles.to_string())
}

type Span<'a> = LocatedSpan<&'a str>;
fn parse_input(
    input: Span,
) -> IResult<Span, Vec<glam::IVec2>> {
    let (input, points) =
        many1(parse_grid_point).parse(input)?;

    Ok((input, points))
}

fn parse_grid_point(
    input: Span,
) -> IResult<Span, glam::IVec2> {
    let (input, grid_point) = preceded(
        many0(alt((line_ending, tag(".")))),
        tag("#"),
    )
    .parse(input)?;
    let (_, pos) = position(grid_point)?;

    Ok((
        input,
        IVec2 {
            x: pos.get_column() as i32 - 1,
            y: pos.location_line() as i32 - 1,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        "196"
    )]
    #[test_log::test]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}

use std::collections::HashMap;

use glam::IVec2;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{self, line_ending},
    combinator::{iterator, opt},
    sequence::preceded,
};
use nom_locate::{LocatedSpan, position};
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (_input, mut traces) = board(input.into()).unwrap();

    let mut modified_a_trace = true;

    while modified_a_trace {
        modified_a_trace = false;
        let next_traces: Vec<_> = traces
            .iter()
            .filter(|(_, trace)| {
                matches!(trace, Trace::Damaged)
            })
            .map(|(pos, _)| pos)
            .copied()
            .collect();

        for pos in next_traces {
            let right = traces.get(&(pos + IVec2::X));
            let left = traces.get(&(pos + IVec2::NEG_X));
            let down = traces.get(&(pos + IVec2::Y));
            let up = traces.get(&(pos + IVec2::NEG_Y));

            let x_must_use = right.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Horizontal
                        | Trace::BottomLeft
                        | Trace::TopLeft
                )
            });
            let neg_x_must_use = left.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Horizontal
                        | Trace::BottomRight
                        | Trace::TopRight
                )
            });

            let y_must_use = down.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Vertical
                        | Trace::TopLeft
                        | Trace::TopRight
                )
            });

            let neg_y_must_use = up.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Vertical
                        | Trace::BottomLeft
                        | Trace::BottomRight
                )
            });
            let must_use_slots = [
                x_must_use,
                neg_x_must_use,
                y_must_use,
                neg_y_must_use,
            ]
            .iter()
            .filter(|valid| **valid)
            .count();

            if must_use_slots == 2 {
                let mut connection = IVec2::ZERO;
                if x_must_use {
                    connection += IVec2::X;
                };
                if neg_x_must_use {
                    connection += IVec2::NEG_X;
                };
                if y_must_use {
                    connection += IVec2::Y;
                };
                if neg_y_must_use {
                    connection += IVec2::NEG_Y;
                };
                let new_connection = match connection {
                    IVec2::ZERO if x_must_use => {
                        Trace::Horizontal
                    }
                    IVec2::ZERO if y_must_use => {
                        Trace::Vertical
                    }
                    IVec2 { x: 1, y: 1 } => {
                        Trace::BottomRight
                    }
                    IVec2 { x: -1, y: 1 } => {
                        Trace::BottomLeft
                    }
                    IVec2 { x: 1, y: -1 } => {
                        Trace::TopRight
                    }
                    IVec2 { x: -1, y: -1 } => {
                        Trace::TopLeft
                    }
                    _ => unreachable!(""),
                };
                *traces.get_mut(&pos).unwrap() =
                    new_connection;
                modified_a_trace = true;
                continue;
            };

            let x_is_valid = right.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Horizontal
                        | Trace::BottomLeft
                        | Trace::TopLeft
                        | Trace::Damaged
                )
            });
            let neg_x_is_valid = left.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Horizontal
                        | Trace::BottomRight
                        | Trace::TopRight
                        | Trace::Damaged
                )
            });

            let y_is_valid = down.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Vertical
                        | Trace::TopLeft
                        | Trace::TopRight
                        | Trace::Damaged
                )
            });

            let neg_y_is_valid = up.is_some_and(|v| {
                matches!(
                    v,
                    Trace::Vertical
                        | Trace::BottomLeft
                        | Trace::BottomRight
                        | Trace::Damaged
                )
            });

            let available_slots = [
                x_is_valid,
                neg_x_is_valid,
                y_is_valid,
                neg_y_is_valid,
            ]
            .iter()
            .filter(|valid| **valid)
            .count();

            if available_slots != 2 {
                continue;
            };
            let mut connection = IVec2::ZERO;
            if x_is_valid {
                connection += IVec2::X;
            };
            if neg_x_is_valid {
                connection += IVec2::NEG_X;
            };
            if y_is_valid {
                connection += IVec2::Y;
            };
            if neg_y_is_valid {
                connection += IVec2::NEG_Y;
            };

            let new_connection = match connection {
                IVec2::ZERO if x_is_valid => {
                    Trace::Horizontal
                }
                IVec2::ZERO if y_is_valid => {
                    Trace::Vertical
                }
                IVec2 { x: 1, y: 1 } => Trace::BottomRight,
                IVec2 { x: -1, y: 1 } => Trace::BottomLeft,
                IVec2 { x: 1, y: -1 } => Trace::TopRight,
                IVec2 { x: -1, y: -1 } => Trace::TopLeft,
                _ => unreachable!(""),
            };

            // info!(
            //     ?pos,
            //     ?new_connection,
            //     x_is_valid,
            //     neg_x_is_valid,
            //     y_is_valid,
            //     neg_y_is_valid,
            //     x=?traces.get(&(pos + IVec2::X)),
            //     neg_x=?traces.get(&(pos + IVec2::NEG_X)),
            //     y=?traces.get(&(pos + IVec2::Y)),
            //     neg_y=?traces.get(&(pos + IVec2::NEG_Y)),
            // );
            *traces.get_mut(&pos).unwrap() = new_connection;
            modified_a_trace = true;
            //            print_traces(&traces);
        }
    }

    print_traces(&traces);
    let sum = traces.iter().map(score).sum::<u64>();

    Ok(sum.to_string())
}
fn score((pos, trace): (&IVec2, &Trace)) -> u64 {
    let base_print_time = match trace {
        Trace::Obstructed => 0,
        Trace::Damaged => 0,
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BottomRight => 5,
        Trace::BottomLeft => 7,
        Trace::TopRight => 11,
        Trace::TopLeft => 13,
    };
    let total = base_print_time
        * (1 + pos.y as u64 + pos.x as u64 * 1000);
    total
}

fn print_traces(traces: &HashMap<IVec2, Trace>) {
    println!("");
    let max_x = traces
        .keys()
        .map(|IVec2 { x, y: _ }| x)
        .max()
        .unwrap()
        + 1;
    let max_y = traces
        .keys()
        .map(|IVec2 { x: _, y }| y)
        .max()
        .unwrap()
        + 1;
    for y in 0..max_y {
        for x in 0..max_x {
            print!(
                "{}",
                traces.get(&IVec2::new(x, y)).unwrap()
            );
        }
        print!("\n");
    }
    println!("");
}

#[derive(Debug)]
enum Trace {
    Obstructed,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}
impl std::fmt::Display for Trace {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let c = match self {
            Trace::Obstructed => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BottomRight => 'F',
            Trace::BottomLeft => '7',
            Trace::TopRight => 'L',
            Trace::TopLeft => 'J',
        };
        use std::fmt::Write;
        f.write_char(c)
    }
}
type Span<'a> = LocatedSpan<&'a str>;

fn board(
    input: Span,
) -> IResult<Span, HashMap<IVec2, Trace>> {
    let mut it = iterator(
        input,
        preceded(
            opt(line_ending),
            (
                position.map(|span: Span| IVec2 {
                    x: span.get_column() as i32 - 1,
                    y: span.location_line() as i32 - 1,
                }),
                trace,
            ),
        ),
    );

    let traces =
        it.by_ref().collect::<HashMap<IVec2, Trace>>();
    let res: IResult<_, _> = it.finish();

    Ok((res?.0, traces))
}

fn trace(input: Span) -> IResult<Span, Trace> {
    alt((
        complete::char('#').map(|_| Trace::Obstructed),
        complete::char('.').map(|_| Trace::Damaged),
        complete::char('|').map(|_| Trace::Vertical),
        complete::char('-').map(|_| Trace::Horizontal),
        complete::char('F').map(|_| Trace::BottomRight),
        complete::char('7').map(|_| Trace::BottomLeft),
        complete::char('L').map(|_| Trace::TopRight),
        complete::char('J').map(|_| Trace::TopLeft),
    ))
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        let input = "...#..
......
F...F.
L..7..
......
...#..";
        assert_eq!("290521", process(input)?);
        Ok(())
    }
    #[test_log::test]
    fn test_process_2() -> miette::Result<()> {
        let input = "F-7
|#|
L-J";
        assert_eq!("50104", process(input)?);
        Ok(())
    }

    #[test_log::test]
    fn test_process_3() -> miette::Result<()> {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!("1853455", process(input)?);
        Ok(())
    }
    #[rstest::rstest]
    #[case(IVec2::new(2, 25), Trace::TopLeft, 26338)]
    #[test_log::test]
    fn test_score(
        #[case] position: IVec2,
        #[case] trace: Trace,
        #[case] result: u64,
    ) -> miette::Result<()> {
        assert_eq!(result, score((&position, &trace)));
        Ok(())
    }
}

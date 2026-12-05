use std::collections::BTreeSet;

use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, space0},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) = buttons(input).unwrap();
    let mut results = BTreeSet::default();
    for ops in buttons
        .iter()
        .permutations(1)
        .chain(
            repeat_n(buttons.iter(), 2)
                .multi_cartesian_product(),
        )
        .chain(
            repeat_n(buttons.iter(), 3)
                .multi_cartesian_product(),
        )
    {
        let mut engine = Engine::default();
        for op in &ops {
            engine.apply(op);
        }
        results.insert(engine.value);
    }

    Ok(results.iter().sum::<i32>().to_string())
}

#[derive(Default)]
struct Engine {
    value: i32,
}

impl Engine {
    fn apply(&mut self, op: &Op) {
        match op {
            Op::Append(value) => {
                self.value = self.value * 10 + value;
            }
            Op::Multiply(value) => {
                self.value *= value;
            }
            Op::Divide(value) => {
                self.value /= value;
            }
            Op::Replace {
                target,
                replacement,
            } => {
                self.value = self
                    .value
                    .to_string()
                    .replace(
                        &target.to_string(),
                        &replacement.to_string(),
                    )
                    .parse::<i32>()
                    .unwrap();
            }
            Op::Octalize => {
                self.value = format!("{:o}", self.value)
                    .parse::<i32>()
                    .unwrap();
            }
            Op::Backspace => {
                self.value = self.value / 10;
            }
        }
    }
}

#[derive(Debug)]
enum Op {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { target: i32, replacement: i32 },
    Octalize,
    Backspace,
}

fn buttons(input: &str) -> IResult<&str, Vec<Op>> {
    // using space0 here specifically so that the test input parses without spaces
    separated_list1(space0, operation).parse(input)
}
fn operation(input: &str) -> IResult<&str, Op> {
    delimited(
        tag("["),
        alt((
            separated_pair(
                complete::i32,
                tag("->"),
                complete::i32,
            )
            .map(|(target, replacement)| {
                Op::Replace {
                    target,
                    replacement,
                }
            }),
            complete::i32.map(Op::Append),
            preceded(tag("*"), complete::i32)
                .map(Op::Multiply),
            preceded(tag("/"), complete::i32)
                .map(Op::Divide),
            tag("oct").map(|_| Op::Octalize),
            tag("bksp").map(|_| Op::Backspace),
        )),
        tag("]"),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case(1, "[9][oct][bksp]")]
    #[case(2, "[9][/2][/2]")]
    #[case(4, "[9][/2]")]
    #[case(5, "[9][oct][/2]")]
    #[case(8, "[9][*9][bksp]")]
    #[case(9, "[9]")]
    #[case(11, "[9][oct]")]
    #[case(13, "[9][oct][oct]")]
    #[case(36, "[9][/2][*9]")]
    #[case(40, "[9][*9][/2]")]
    #[case(49, "[9][9][/2]")]
    #[case(81, "[9][*9]")]
    #[case(89, "[9][*9][1->9]")]
    #[case(99, "[9][9]")]
    #[case(119, "[9][oct][9]")]
    #[case(121, "[9][*9][oct]")]
    #[case(143, "[9][9][oct]")]
    #[case(729, "[9][*9][*9]")]
    #[case(819, "[9][*9][9]")]
    #[case(891, "[9][9][*9]")]
    #[case(999, "[9][9][9]")]
    #[test_log::test]
    fn test_cases(
        #[case] expected: i32,
        #[case] input: &str,
    ) {
        use tracing::info;

        info!(?input);
        let ops = buttons(input).unwrap().1;
        let mut engine = Engine::default();
        for op in ops {
            engine.apply(&op);
            info!(?op, after = engine.value);
        }
        assert_eq!(expected, engine.value);
    }
}

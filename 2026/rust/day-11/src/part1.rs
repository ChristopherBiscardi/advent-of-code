use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{
        self, line_ending, space0, space1,
    },
    combinator::opt,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (input, rules) = nom::combinator::complete(rules)
        .parse(input.trim())
        .unwrap();

    let mut acc = 2026;
    for Rule { guard, operation } in rules {
        let should_run = if let Some(g) = guard {
            match g {
                Guard::LessThan(i) => acc < i,
                Guard::GreaterThan(i) => acc > i,
            }
        } else {
            true
        };

        if should_run {
            match operation {
                Operation::Add(i) => {
                    acc += i;
                }
                Operation::Subtract(i) => {
                    acc = i - acc;
                }
            }
        }
    }
    Ok(acc.to_string())
}

#[derive(Debug)]
struct Rule {
    guard: Option<Guard>,
    operation: Operation,
}

#[derive(Debug)]
enum Guard {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug)]
enum Operation {
    /// acc on left
    Add(i64),
    /// acc on right
    Subtract(i64),
}

fn rules(input: &str) -> IResult<&str, Vec<Rule>> {
    separated_list1(line_ending, rule).parse(input)
}
fn rule(input: &str) -> IResult<&str, Rule> {
    preceded(
        tag("acc = "),
        (operation, opt(preceded(space1, guard))).map(
            |(operation, guard)| Rule { guard, operation },
        ),
    )
    .parse(input)
}
fn operation(input: &str) -> IResult<&str, Operation> {
    alt((add, sub)).parse(input)
}
fn add(input: &str) -> IResult<&str, Operation> {
    preceded(tag("acc + "), complete::i64)
        .map(Operation::Add)
        .parse(input)
}
fn sub(input: &str) -> IResult<&str, Operation> {
    terminated(complete::i64, tag(" - acc"))
        .map(Operation::Subtract)
        .parse(input)
}
fn guard(input: &str) -> IResult<&str, Guard> {
    preceded(
        tag("if acc "),
        alt((
            preceded((tag(">"), space1), complete::i64)
                .map(Guard::GreaterThan),
            preceded((tag("<"), space1), complete::i64)
                .map(Guard::LessThan),
        )),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!("3545", process(input)?);
        Ok(())
    }
    #[rstest::rstest]
    #[case("acc = acc + 48 if acc < 460")]
    #[case("acc = 1538 - acc")]
    #[case("acc = 2109 - acc if acc > 1055")]
    #[case("acc = acc + 513")]
    #[case("acc = acc + -8 if acc > 1554")]
    #[case("acc = 3937 - acc")]
    #[case("acc = 4773 - acc if acc > 2385")]
    #[case("acc = acc + 1 if acc > 2380")]
    #[case("acc = 4765 - acc if acc < 2382")]
    #[case("acc = acc + -1 if acc < 2384")]
    #[case("acc = 4769 - acc if acc < 2385")]
    #[case("acc = acc + -359")]
    #[test_log::test]
    fn text_parsing(#[case] input: &str) {
        let result = rules.parse(input);
        assert!(result.is_ok());
    }
}

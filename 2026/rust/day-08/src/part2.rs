use nom::{
    IResult, Parser,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    sequence::{delimited, preceded},
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_input, meta) = meta(input).unwrap();
    let mut i = 60;
    let mut sequence_len = i - meta.seed.len();

    for _ in 0..8 {
        dbg!(sequence_len);
        sequence_len = step_id(sequence_len);
    }

    Ok("".to_string())
}

fn step_id(x: usize) -> usize {
    (2 * x).isqrt() + 1
}

#[derive(Debug)]
struct Meta<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn meta(input: &str) -> IResult<&str, Meta> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(
            tag("Password start: "),
            complete::usize,
            line_ending,
        ),
        preceded(
            tag("Password length: "),
            complete::usize,
        ),
    )
        .map(|(seed, start, length)| Meta {
            seed,
            start,
            length,
        })
        .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("dceacbed", process(input)?);
        Ok(())
    }
}

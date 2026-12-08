use nom::{
    IResult, Parser,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    sequence::{delimited, preceded},
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_input, meta) = meta(input).unwrap();
    let mut generation =
        meta.seed.chars().collect::<Vec<_>>();
    let mut step = 1;
    while generation.len() < (meta.start + meta.length) {
        let rev_data: Vec<_> = generation
            .iter()
            .copied()
            .skip(step - 1)
            .take(step)
            .rev()
            .collect();
        generation.extend(rev_data);
        step += 1;
    }

    Ok(generation
        .iter()
        .skip(meta.start - 1)
        .take(meta.length)
        .collect::<String>())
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

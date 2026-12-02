use std::collections::HashMap;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut results: HashMap<&str, usize> =
        HashMap::default();
    for line in input.lines() {
        results
            .entry(&line)
            .and_modify(|entry| {
                *entry += 1;
            })
            .or_insert(1);
    }
    let mut results = results.iter().collect::<Vec<_>>();
    results.sort_by_key(|result| result.1);

    let result: usize = results
        .iter()
        .rev()
        .take(3)
        .map(|(key, _)| key.parse::<usize>().unwrap())
        .product();

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}

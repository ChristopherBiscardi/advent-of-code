use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let mut counts = vec![];

    for code in input.lines() {
        info!("## {}", code);
        let max_len = code.len();
        'chunklen: for chunk in 1..=max_len {
            // a pattern
            let mut pattern =
                code[0..chunk].chars().collect::<Vec<_>>();
            info!(?chunk, ?pattern);
            let mut indices =
                (0..pattern.len()).into_iter().cycle();
            for c in code.chars() {
                let current_index = indices.next().unwrap();
                if c == '?' {
                    continue;
                }
                let pattern_char = pattern[current_index];
                if pattern_char == '?' {
                    pattern[current_index] = c;
                    continue;
                }
                if pattern_char != c {
                    continue 'chunklen;
                }
            }
            // made it
            counts.push(pattern.len());
            break;
        }
    }

    Ok(counts.iter().sum::<usize>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}

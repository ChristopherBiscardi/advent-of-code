use std::collections::HashMap;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let input = input.trim_suffix("\n");
    let mut bag: HashMap<char, usize> = HashMap::default();
    for character in input.chars() {
        bag.entry(character)
            .and_modify(|entry| {
                *entry += 1;
            })
            .or_insert(1);
    }
    let mut waypoints_rev = "roygbv".chars().rev().cycle();
    let mut waypoints = "roygbv".chars().cycle();
    // move robot onto starting position

    let mut max_input = vec![];
    let mut current_waypoint = waypoints.next().unwrap();
    while !bag.is_empty() {
        let mut it = (&mut waypoints_rev)
            .skip_while(|c| c != &current_waypoint);
        let next_waypoint = loop {
            let next = it.next().unwrap();
            let entry = bag.get_mut(&next);
            if let Some(value) = entry
                && *value > 0
            {
                *value -= 1;

                let return_value = *value;
                if return_value == 0 {
                    bag.remove(&next);
                }
                break next;
            }
        };

        max_input.push(next_waypoint);
        current_waypoint = next_waypoint;
    }

    // run input
    let mut waypoints = "roygbv".chars().cycle();
    // move robot onto starting position
    let _current_waypoint = waypoints.next().unwrap();
    let mut moves = 0;
    for next_waypoint in max_input.iter() {
        let index = waypoints
            .position(|waypoint| waypoint == *next_waypoint)
            .unwrap();
        moves += index + 1;
    }

    Ok(moves.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}

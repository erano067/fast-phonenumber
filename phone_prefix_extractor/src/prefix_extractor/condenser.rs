use std::collections::HashMap;

/// Condenses prefixes by merging siblings that cover all digits 0-9.
///
/// For a given length, if we have prefixes "120", "121", ..., "129",
/// they are condensed into "12". This process is repeated recursively.
///
/// The `prefixes_by_length` map maps the *total phone number length* to the list of prefixes.
/// Condensing a prefix does not change the total phone number length it matches.
pub fn condense_prefixes(
    mut prefixes_by_length: HashMap<usize, Vec<String>>,
) -> HashMap<usize, Vec<String>> {
    for prefixes in prefixes_by_length.values_mut() {
        condense_list(prefixes);
    }
    prefixes_by_length
}

fn condense_list(prefixes: &mut Vec<String>) {
    loop {
        let mut parent_map: HashMap<String, Vec<char>> = HashMap::new();
        let mut others = Vec::new();

        for p in prefixes.iter() {
            if let Some(last_char) = p.chars().last() {
                if last_char.is_ascii_digit() {
                    let parent = &p[0..p.len() - 1];
                    parent_map
                        .entry(parent.to_string())
                        .or_default()
                        .push(last_char);
                } else {
                    others.push(p.clone());
                }
            } else {
                others.push(p.clone());
            }
        }

        let mut new_prefixes = others;
        let mut changed = false;

        for (parent, mut chars) in parent_map {
            chars.sort_unstable();
            chars.dedup();

            // Check if we have all digits 0-9
            if chars.len() == 10
                && chars.first() == Some(&'0')
                && chars.last() == Some(&'9')
                && chars.iter().zip('0'..='9').all(|(a, b)| *a == b)
            {
                new_prefixes.push(parent);
                changed = true;
            } else {
                // Not full set, add back original children
                for c in chars {
                    let mut s = parent.clone();
                    s.push(c);
                    new_prefixes.push(s);
                }
            }
        }

        *prefixes = new_prefixes;
        if !changed {
            break;
        }
    }
    prefixes.sort_unstable();
    prefixes.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    fn test_condense_simple() {
        let mut input = HashMap::new();
        let mut prefixes = vec![];
        for i in 0..10 {
            prefixes.push(format!("12{}", i));
        }
        input.insert(10, prefixes);

        let result = condense_prefixes(input);
        assert_eq!(result[&10], vec!["12"]);
    }

    #[rstest]
    fn test_condense_recursive() {
        let mut input = HashMap::new();
        let mut prefixes = vec![];
        // 100..199 -> 1
        for i in 0..100 {
            prefixes.push(format!("1{:02}", i));
        }
        input.insert(10, prefixes);

        let result = condense_prefixes(input);
        assert_eq!(result[&10], vec!["1"]);
    }

    #[rstest]
    fn test_condense_partial() {
        let mut input = HashMap::new();
        let prefixes = vec!["120".to_string(), "121".to_string(), "122".to_string()];
        input.insert(10, prefixes.clone());

        let result = condense_prefixes(input);
        let mut expected = prefixes;
        expected.sort();
        assert_eq!(result[&10], expected);
    }

    #[rstest]
    fn test_condense_mixed() {
        let mut input = HashMap::new();
        let mut prefixes = vec!["13".to_string()]; // Should stay
        for i in 0..10 {
            prefixes.push(format!("12{}", i)); // Should become 12
        }
        input.insert(10, prefixes);

        let result = condense_prefixes(input);
        let mut expected = vec!["12".to_string(), "13".to_string()];
        expected.sort();
        assert_eq!(result[&10], expected);
    }
}

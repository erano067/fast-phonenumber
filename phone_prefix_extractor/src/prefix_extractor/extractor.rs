use std::collections::HashMap;

use crate::prefix_extractor::tokenizer::Token;

#[derive(Clone, Debug)]
struct State {
    prefix: String,
    length: usize,
}

impl State {
    fn new(prefix: String, length: usize) -> Self {
        Self { prefix, length }
    }
}

pub fn extract_prefixes_from_tokens(tokens: &[Token]) -> HashMap<usize, Vec<String>> {
    let initial_states = vec![State::new(String::new(), 0)];
    let final_states = process_sequence(tokens, initial_states);

    let mut result: HashMap<usize, Vec<String>> = HashMap::new();

    for state in final_states {
        if state.length > 0 {
            result.entry(state.length).or_default().push(state.prefix);
        }
    }

    for list in result.values_mut() {
        list.sort_unstable();
        list.dedup();
    }

    result
}

fn process_sequence(tokens: &[Token], states: Vec<State>) -> Vec<State> {
    let alternatives = split_by_alternation(tokens);
    if alternatives.len() > 1 {
        let mut combined = Vec::new();
        for alt in alternatives {
            combined.extend(process_linear_sequence(alt, states.clone()));
        }
        combined
    } else {
        process_linear_sequence(tokens, states)
    }
}

fn process_linear_sequence(tokens: &[Token], input_states: Vec<State>) -> Vec<State> {
    if tokens.is_empty() {
        return input_states;
    }

    let token = &tokens[0];
    let remaining = &tokens[1..];

    let (quantifier, remaining_after_q) = if !remaining.is_empty() {
        match remaining[0] {
            Token::Quantifier(min, max) => (Some((min, max)), &remaining[1..]),
            _ => (None, remaining),
        }
    } else {
        (None, remaining)
    };

    let mut next_states = Vec::new();
    let (q_min, q_max) = quantifier.unwrap_or((1, Some(1)));
    let effective_max = q_max.unwrap_or(20);

    let tail_lengths = if matches!(token, Token::DigitPlaceholder) {
        analyze_tail_purity(remaining_after_q)
    } else {
        None
    };

    if let Some(tail_lens) = tail_lengths {
        for state in input_states {
            for count in q_min..=effective_max {
                for tail_len in &tail_lens {
                    let total_added_len = count + tail_len;
                    next_states.push(State::new(
                        state.prefix.clone(),
                        state.length + total_added_len,
                    ));
                }
            }
        }
        return next_states;
    }

    for state in input_states {
        let mut branches = vec![state];
        let mut gathered_results = Vec::new();

        if q_min == 0 {
            gathered_results.push(branches[0].clone());
        }

        for c in 1..=effective_max {
            let mut new_branches = Vec::new();
            for b in branches {
                new_branches.extend(expand_single_token(token, b));
            }
            branches = new_branches;

            if c >= q_min {
                gathered_results.extend(branches.clone());
            }
        }

        next_states.extend(process_linear_sequence(remaining_after_q, gathered_results));
    }

    next_states
}

fn expand_single_token(token: &Token, mut state: State) -> Vec<State> {
    match token {
        Token::Literal(ch) => {
            state.prefix.push(*ch);
            state.length += 1;
            vec![state]
        }
        Token::DigitPlaceholder => {
            let mut res = Vec::with_capacity(10);
            for ch in '0'..='9' {
                let mut s = state.clone();
                s.prefix.push(ch);
                s.length += 1;
                res.push(s);
            }
            res
        }
        Token::CharClass(chars) => chars
            .iter()
            .map(|&ch| {
                let mut s = state.clone();
                s.prefix.push(ch);
                s.length += 1;
                s
            })
            .collect(),
        Token::Group(inner_tokens) => process_sequence(inner_tokens, vec![state]),
        _ => vec![state],
    }
}

fn analyze_tail_purity(tokens: &[Token]) -> Option<Vec<usize>> {
    if tokens.is_empty() {
        return Some(vec![0]);
    }

    let alternatives = split_by_alternation(tokens);
    if alternatives.len() > 1 {
        let mut combined_lens = Vec::new();
        for alt in alternatives {
            let lens = analyze_linear_tail(alt)?;
            combined_lens.extend(lens);
        }
        combined_lens.sort_unstable();
        combined_lens.dedup();
        return Some(combined_lens);
    }

    analyze_linear_tail(tokens)
}

fn analyze_linear_tail(tokens: &[Token]) -> Option<Vec<usize>> {
    let mut possible_lengths = vec![0];
    let mut i = 0;

    while i < tokens.len() {
        let token = &tokens[i];

        let (quantifier, step) = if i + 1 < tokens.len() {
            match tokens[i + 1] {
                Token::Quantifier(min, max) => (Some((min, max)), 2),
                _ => (None, 1),
            }
        } else {
            (None, 1)
        };

        let (q_min, q_max) = quantifier.unwrap_or((1, Some(1)));
        let effective_max = q_max.unwrap_or(20);

        match token {
            Token::DigitPlaceholder => {
                let mut new_lengths = Vec::new();
                for len in possible_lengths {
                    for add in q_min..=effective_max {
                        new_lengths.push(len + add);
                    }
                }
                possible_lengths = new_lengths;
            }
            Token::Group(inner) => {
                let group_lens = analyze_tail_purity(inner)?;

                let mut new_lengths = Vec::new();
                for base_len in possible_lengths {
                    for _q in q_min..=effective_max {
                        for gl in &group_lens {
                            for count in q_min..=effective_max {
                                new_lengths.push(base_len + (gl * count));
                            }
                        }
                    }
                }
                possible_lengths = new_lengths;
            }
            Token::Quantifier(_, _) => {}
            Token::Alternation => {}
            _ => return None,
        }

        i += step;
    }

    possible_lengths.sort_unstable();
    possible_lengths.dedup();
    Some(possible_lengths)
}

fn split_by_alternation(tokens: &[Token]) -> Vec<&[Token]> {
    let mut result = Vec::new();
    let mut start = 0;
    for (i, token) in tokens.iter().enumerate() {
        if matches!(token, Token::Alternation) {
            if i >= start {
                result.push(&tokens[start..i]);
            }
            start = i + 1;
        }
    }
    if start <= tokens.len() {
        result.push(&tokens[start..]);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_il_pattern() {
        // 5\d{8}
        // Tokens: Literal('5'), DigitPlaceholder, Quantifier(8, 8)
        let tokens = vec![
            Token::Literal('5'),
            Token::DigitPlaceholder,
            Token::Quantifier(8, Some(8)),
        ];

        let result = extract_prefixes_from_tokens(&tokens);
        println!("Result: {:?}", result);

        assert!(result.contains_key(&9));
        assert!(result[&9].contains(&"5".to_string()));
    }

    #[test]
    fn test_extract_il_complex() {
        let group_content = vec![
            Token::Literal('5'),
            Token::Literal('0'),
            Token::Alternation,
            Token::Literal('9'),
            Token::CharClass(vec!['1', '2', '3', '4', '5', '6', '7', '8', '9']),
        ];

        let tokens = vec![
            Token::Group(group_content),
            Token::DigitPlaceholder,
            Token::Quantifier(7, Some(7)),
        ];

        let result = extract_prefixes_from_tokens(&tokens);
        println!("Result: {:?}", result);

        assert!(result.contains_key(&9));
        assert!(result[&9].contains(&"50".to_string()));
        assert!(result[&9].contains(&"91".to_string()));
    }
}

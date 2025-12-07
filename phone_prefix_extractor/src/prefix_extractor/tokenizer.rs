#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Literal(char),
    // Stores the allowed chars.
    // Optimization: If this is 0-9, we often convert to DigitPlaceholder in the tokenizer
    CharClass(Vec<char>),
    Group(Vec<Token>),
    Alternation,
    DigitPlaceholder, // Represents \d OR [0-9]
    Quantifier(usize, Option<usize>),
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    let chars: Vec<char> = pattern.chars().collect();
    tokenize_chars(&chars, 0, chars.len()).0
}

fn tokenize_chars(chars: &[char], start: usize, end: usize) -> (Vec<Token>, usize) {
    let mut tokens = Vec::new();
    let mut i = start;

    while i < end {
        match chars[i] {
            '(' => {
                let (group_tokens, next_i) = parse_group(chars, i);
                tokens.push(Token::Group(group_tokens));
                i = next_i;
            }
            '[' => {
                let (class_content, next_i) = parse_char_class(chars, i);
                let expanded = expand_character_class(&class_content);

                // OPTIMIZATION: If class is exactly 0-9, treat as \d
                if is_full_digit_range(&expanded) {
                    tokens.push(Token::DigitPlaceholder);
                } else {
                    tokens.push(Token::CharClass(expanded));
                }
                i = next_i;
            }
            '\\' => {
                if i + 1 < chars.len() && chars[i + 1] == 'd' {
                    tokens.push(Token::DigitPlaceholder);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            '|' => {
                tokens.push(Token::Alternation);
                i += 1;
            }
            '{' => {
                let (quantifier, next_i) = parse_quantifier_braces(chars, i);
                if let Some(q) = quantifier {
                    tokens.push(q);
                    i = next_i;
                } else {
                    tokens.push(Token::Literal('{'));
                    i += 1;
                }
            }
            '?' => {
                // Treats ? as {0,1}
                tokens.push(Token::Quantifier(0, Some(1)));
                i += 1;
            }
            ')' => break,
            ch if ch.is_whitespace() => {
                i += 1;
            }
            ch => {
                tokens.push(Token::Literal(ch));
                i += 1;
            }
        }
    }

    (tokens, i)
}

fn is_full_digit_range(chars: &[char]) -> bool {
    // Check if the vector contains exactly 0..9
    if chars.len() != 10 {
        return false;
    }
    // Assuming sorted/dedupped by expand_character_class
    chars[0] == '0' && chars[9] == '9'
}

// ... (Helper functions: parse_group, parse_char_class, parse_quantifier_braces remain same as previous answer) ...

fn parse_group(chars: &[char], start: usize) -> (Vec<Token>, usize) {
    let is_non_capturing =
        start + 2 < chars.len() && chars[start + 1] == '?' && chars[start + 2] == ':';
    let inner_start = if is_non_capturing {
        start + 3
    } else {
        start + 1
    };
    let close_paren = find_matching_paren(chars, start);

    match close_paren {
        Some(end) => {
            let (tokens, _) = tokenize_chars(chars, inner_start, end);
            (tokens, end + 1)
        }
        None => (Vec::new(), chars.len()),
    }
}

fn find_matching_paren(chars: &[char], start: usize) -> Option<usize> {
    let mut depth = 1;
    let mut i = start + 1;
    while i < chars.len() && depth > 0 {
        match chars[i] {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    if depth == 0 { Some(i - 1) } else { None }
}

fn parse_char_class(chars: &[char], start: usize) -> (String, usize) {
    let class_start = start + 1;
    let end = chars[class_start..]
        .iter()
        .position(|&c| c == ']')
        .map(|p| class_start + p);
    match end {
        Some(e) => (chars[class_start..e].iter().collect(), e + 1),
        None => (String::new(), chars.len()),
    }
}

fn parse_quantifier_braces(chars: &[char], start: usize) -> (Option<Token>, usize) {
    let end = chars[start..]
        .iter()
        .position(|&c| c == '}')
        .map(|p| start + p);
    if let Some(e) = end {
        let content: String = chars[start + 1..e].iter().collect();
        let parts: Vec<&str> = content.split(',').collect();
        if parts.len() == 2 {
            let min = parts[0].trim().parse::<usize>().ok();
            let max = parts[1].trim().parse::<usize>().ok();
            match (min, max) {
                (Some(n), Some(m)) => return (Some(Token::Quantifier(n, Some(m))), e + 1),
                (Some(n), None) => return (Some(Token::Quantifier(n, None)), e + 1),
                _ => {}
            }
        } else if let Ok(n) = parts[0].trim().parse::<usize>() {
            return (Some(Token::Quantifier(n, Some(n))), e + 1);
        }
    }
    (None, start)
}

fn expand_character_class(class: &str) -> Vec<char> {
    let chars: Vec<char> = class.chars().collect();
    let mut result = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if i + 2 < chars.len() && chars[i + 1] == '-' {
            let start = chars[i] as u32;
            let end = chars[i + 2] as u32;
            if start <= end {
                for code in start..=end {
                    if let Some(ch) = char::from_u32(code) {
                        result.push(ch);
                    }
                }
            }
            i += 3;
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    result.sort_unstable();
    result.dedup();
    result
}

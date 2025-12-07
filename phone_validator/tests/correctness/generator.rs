#![allow(clippy::unwrap_used)]

use super::types::{FormatStyle, GenerationRules};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const COMMON_COUNTRY_CODES: &[&str] = &[
    "1", "7", "20", "27", "30", "31", "32", "33", "34", "36", "39", "40", "41", "43", "44", "45",
    "46", "47", "48", "49", "51", "52", "53", "54", "55", "56", "57", "58", "60", "61", "62", "63",
    "64", "65", "66", "81", "82", "84", "86", "90", "91", "92", "93", "94", "95", "98", "212",
    "213", "216", "218", "220", "221", "222", "223", "224", "225", "226", "227", "228", "229",
    "230", "231", "232", "233", "234", "235", "236", "237", "238", "239", "240", "241", "242",
    "243", "244", "245", "246", "248", "249", "250", "251", "252", "253", "254", "255", "256",
    "257", "258", "260", "261", "262", "263", "264", "265", "266", "267", "268", "269", "290",
    "291", "297", "298", "299", "350", "351", "352", "353", "354", "355", "356", "357", "358",
    "359", "370", "371", "372", "373", "374", "375", "376", "377", "378", "380", "381", "382",
    "383", "385", "386", "387", "389", "420", "421", "423", "500", "501", "502", "503", "504",
    "505", "506", "507", "508", "509", "590", "591", "592", "593", "594", "595", "596", "597",
    "598", "599", "670", "672", "673", "674", "675", "676", "677", "678", "679", "680", "681",
    "682", "683", "684", "685", "686", "687", "688", "689", "690", "691", "692", "850", "852",
    "853", "855", "856", "880", "886", "960", "961", "962", "963", "964", "965", "966", "967",
    "968", "970", "971", "972", "973", "974", "975", "976", "977", "992", "993", "994", "995",
    "996", "998",
];

const PLUS_PROBABILITY: f64 = 0.7;
const COUNTRY_CODE_PROBABILITY: f64 = 0.8;
const TRUNK_PREFIX_PROBABILITY: f64 = 0.2;
const REAL_COUNTRY_CODE_PROBABILITY: f64 = 0.8;
const TRUNK_PARENTHESES_PROBABILITY: f64 = 0.5;

pub struct PhoneNumberGenerator {
    rng: StdRng,
    rules: GenerationRules,
}

impl PhoneNumberGenerator {
    pub fn new(seed: u64, rules: GenerationRules) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
            rules,
        }
    }

    pub fn generate_batch(&mut self, count: usize) -> Vec<String> {
        (0..count).map(|_| self.generate()).collect()
    }

    fn generate(&mut self) -> String {
        if self.rng.random_bool(self.rules.invalid_probability) {
            return self.generate_invalid();
        }
        self.generate_valid_pattern()
    }

    fn generate_valid_pattern(&mut self) -> String {
        let mut parts = Vec::new();

        let has_plus = self
            .rules
            .has_plus
            .unwrap_or_else(|| self.rng.random_bool(PLUS_PROBABILITY));
        let has_country_code = self
            .rules
            .has_country_code
            .unwrap_or_else(|| self.rng.random_bool(COUNTRY_CODE_PROBABILITY));

        if has_country_code {
            if has_plus {
                parts.push("+".to_string());
            }
            let cc_digits = self.random_range_u8(self.rules.country_code_digits);
            parts.push(self.generate_country_code(cc_digits));
        }

        let has_trunk = self
            .rules
            .has_trunk_prefix
            .unwrap_or_else(|| self.rng.random_bool(TRUNK_PREFIX_PROBABILITY));
        if has_trunk && !has_country_code {
            parts.push(self.generate_trunk_prefix());
        }

        let area_digits = self.random_range_u8(self.rules.area_code_digits);
        parts.push(self.generate_digits(area_digits as usize));

        let current_digit_count = self.count_digits(&parts);
        let target_length = self.random_range_u8(self.rules.total_length) as usize;

        if target_length > current_digit_count {
            let remaining = target_length - current_digit_count;
            parts.push(self.generate_digits(remaining));
        }

        let style_idx = self.rng.random_range(0..self.rules.formatting_styles.len());
        let style = self.rules.formatting_styles[style_idx];
        self.apply_formatting(&parts.join(""), style)
    }

    fn generate_invalid(&mut self) -> String {
        let invalid_type = self.rng.random_range(0..6);

        match invalid_type {
            0 => self.generate_too_short(),
            1 => self.generate_too_long(),
            2 => self.generate_invalid_country_code(),
            3 => self.generate_all_zeros(),
            4 => self.generate_with_letters(),
            _ => self.generate_invalid_format_chars(),
        }
    }

    fn generate_too_short(&mut self) -> String {
        let len = self.rng.random_range(1..5);
        self.generate_digits(len)
    }

    fn generate_too_long(&mut self) -> String {
        let len = self.rng.random_range(20..30);
        self.generate_digits(len)
    }

    fn generate_invalid_country_code(&mut self) -> String {
        let code = self.rng.random_range(900..999);
        format!("+{code}")
    }

    fn generate_all_zeros(&mut self) -> String {
        let len = self.rng.random_range(8..12);
        "0".repeat(len)
    }

    fn generate_with_letters(&mut self) -> String {
        let mut s = self.generate_digits(10);
        let pos_idx = self.rng.random_range(0..s.len());
        if let Some(pos) = s.chars().nth(pos_idx) {
            s = s.replacen(pos, "X", 1);
        }
        s
    }

    fn generate_invalid_format_chars(&mut self) -> String {
        let digits = self.generate_digits(10);
        format!("{}#{}#{}", &digits[0..3], &digits[3..6], &digits[6..])
    }

    fn generate_country_code(&mut self, digits: u8) -> String {
        if self.rng.random_bool(REAL_COUNTRY_CODE_PROBABILITY) {
            let idx = self.rng.random_range(0..COMMON_COUNTRY_CODES.len());
            COMMON_COUNTRY_CODES[idx].to_string()
        } else {
            self.generate_digits(digits as usize)
        }
    }

    fn generate_trunk_prefix(&mut self) -> String {
        if self.rng.random_bool(TRUNK_PARENTHESES_PROBABILITY) {
            "0".to_string()
        } else {
            "(0)".to_string()
        }
    }

    fn generate_digits(&mut self, count: usize) -> String {
        (0..count)
            .map(|_| {
                let digit = self.rng.random_range(0..10);
                char::from_digit(digit, 10).unwrap()
            })
            .collect()
    }

    fn apply_formatting(&mut self, number: &str, style: FormatStyle) -> String {
        match style {
            FormatStyle::None => number.to_string(),
            FormatStyle::Spaces => self.insert_separators(number, ' '),
            FormatStyle::Hyphens => self.insert_separators(number, '-'),
            FormatStyle::Dots => self.insert_separators(number, '.'),
            FormatStyle::Parentheses => self.apply_parentheses(number),
            FormatStyle::Mixed => self.apply_mixed_formatting(number),
        }
    }

    fn insert_separators(&self, number: &str, sep: char) -> String {
        let mut result = String::new();
        let mut digit_count = 0;

        for ch in number.chars() {
            if ch.is_ascii_digit() {
                if digit_count > 0 && digit_count % 3 == 0 {
                    result.push(sep);
                }
                result.push(ch);
                digit_count += 1;
            } else {
                result.push(ch);
            }
        }

        result
    }

    fn apply_parentheses(&self, number: &str) -> String {
        if number.len() < 8 {
            return number.to_string();
        }

        let digits: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
        let has_plus = number.starts_with('+');

        if digits.len() >= 10 {
            let (prefix, rest) = if has_plus && digits.len() >= 11 {
                (format!("+{} ", &digits[0..1]), &digits[1..])
            } else {
                ("".to_string(), digits.as_str())
            };

            if rest.len() >= 9 {
                format!("{}({}) {}-{}", prefix, &rest[0..3], &rest[3..6], &rest[6..])
            } else {
                number.to_string()
            }
        } else {
            number.to_string()
        }
    }

    fn apply_mixed_formatting(&mut self, number: &str) -> String {
        let styles = [
            FormatStyle::Spaces,
            FormatStyle::Hyphens,
            FormatStyle::Parentheses,
        ];
        let idx = self.rng.random_range(0..styles.len());
        let style = styles[idx];
        self.apply_formatting(number, style)
    }

    fn count_digits(&self, parts: &[String]) -> usize {
        parts
            .iter()
            .map(|p| p.chars().filter(|c| c.is_ascii_digit()).count())
            .sum()
    }

    fn random_range_u8(&mut self, range: (u8, u8)) -> u8 {
        self.rng.random_range(range.0..=range.1)
    }
}

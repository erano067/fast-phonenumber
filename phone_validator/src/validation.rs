pub mod prefix_automaton;
mod validators;

pub use validators::{
    validate_any, validate_any_with_reason, validate_in_countries, validate_in_country,
};

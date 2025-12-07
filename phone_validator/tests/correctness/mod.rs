mod generator;
mod metrics;
mod reporter;
mod types;
mod validator;

pub use generator::PhoneNumberGenerator;
pub use metrics::calculate_metrics;
pub use reporter::{assert_metrics_acceptable, print_summary, save_results};
pub use types::GenerationRules;
pub use validator::validate_all;

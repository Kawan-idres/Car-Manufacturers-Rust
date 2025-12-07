pub mod models;
pub mod database;
pub mod utils;

// Re-export commonly used items
pub use models::{Car, Manufacturer};
pub use database::Database;
pub use utils::{print_header, print_section};
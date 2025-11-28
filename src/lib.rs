//! Rust bindings to the [Grocy](https://grocy.info/) API.

pub mod client;
#[cfg(test)]
mod test_utils;
pub mod types;

pub use client::Grocy;
pub use types::{Id, Product, Recipe, RecipePos, Stock};

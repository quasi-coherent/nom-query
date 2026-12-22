//! # nom-query
//!
//! A [`nom`] parser library for SQL.
//!
//! [`nom`]: https://docs.rs/nom/8.0.0/nom/
pub mod bytes;
pub mod dialect;

mod parser;
pub use parser::{Statement, Statements};

pub use nom::{IResult, Parser};

//! Corporate migration job API — VBA extract/transpile, never execute (ADR-0032).

pub mod auth;
pub mod server;

pub use server::{router, AppState};

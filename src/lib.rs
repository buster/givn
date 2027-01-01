//! givn library crate — exported for integration test access.
//!
//! Modules mirror `main.rs` but with `pub` visibility so that integration
//! tests (especially the Gherkin runner) can import and test internal
//! subsystems at module boundaries (e.g. `config::overlay::apply`).

pub mod clean_trunk;
pub mod cli;
pub mod cobertura;
pub mod config;
pub mod coverage;
pub mod error;
pub mod fossil;
pub mod gherkin;
pub mod git;
pub mod history;
pub mod hooks;
pub mod integrity_hook;
pub mod ise;
pub mod kokomo;
pub mod outline;
pub mod overlap;
pub mod proof;
pub mod review_context;
pub mod scm;
pub mod skills;
pub mod spec;
pub mod spec_paths;
pub mod state;
pub mod subprocess;
pub mod visual;

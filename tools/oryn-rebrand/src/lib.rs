//! Import and rebrand an upstream Craft application into the Oryn suite.
//!
//! The crate is split so the decision-making half is pure and testable:
//! `content`, `rules` and `plan` never touch the filesystem; `apply` and the
//! tree reader do.

pub mod apply;
pub mod content;
pub mod licenses;
pub mod plan;
pub mod rules;
pub mod scan;

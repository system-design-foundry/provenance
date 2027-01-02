#![doc = include_str!("../README.md")]
//! A reusable semantic library for binary/text locations and token origins.
//!
//! Import [`library`]'s draft into a Builder program. Runtime algorithms are
//! ordinary Builder nodes; this crate does not implement a second Rust engine.
//! See the repository README for coordinates, retention, and integration.
mod recipe;
pub use chirp as builder;
pub use recipe::{library, library_key, packaged_library, packaged_symbols, Library};

/// The explicitly published token templates for consumer-owned payload types.
/// Non-generic provenance operations remain compiled artifact imports.
pub fn template_package() -> Result<builder::templates::TemplatePackage, Vec<builder::Diagnostic>> {
    let checked = builder::Linker::new_library(packaged_library())
        .link()?
        .check()?;
    builder::templates::TemplatePackage::from_checked(
        &checked,
        ["make_token", "derive_token"].map(|name| builder::ExportId::new(library_key(), [name])),
        [builder::ExportId::new(library_key(), ["Token"])],
    )
}

pub use recipe::custody::{custody_key, custody_library, custody_library_at, CustodyLibrary};

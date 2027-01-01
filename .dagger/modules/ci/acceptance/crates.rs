//! The acceptance's module whose crate depends on one from crates.io and on one elsewhere
//! in the workspace.

pub mod dagger_generated;

/// Root object of a module that depends on other crates.
#[dagger_sdk::object(root, rename = "Crates")]
pub struct Crates {}

#[dagger_sdk::methods]
impl Crates {
    /// Constructs the root object.
    #[dagger(constructor, rename = "crates")]
    pub fn new() -> Crates {
        Crates {}
    }

    /// What the two crates answer.
    #[dagger(function)]
    pub fn answer(&self) -> String {
        format!("{} {}", shared::word(), hex::encode("crate"))
    }
}

//! Build-time validation of the compiled Seed configuration.

#[path = "src/model.rs"]
mod model;
#[path = "src/sanitize.rs"]
mod sanitize;
#[path = "src/validation.rs"]
mod validation;

fn main() {
    for path in [
        "seed/papyrus.config.yml",
        "src/model.rs",
        "src/sanitize.rs",
        "src/validation.rs",
        "src/validation/document.rs",
        "src/validation/fields.rs",
        "src/validation/rules.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let seed = include_str!("seed/papyrus.config.yml");
    let config: model::Config =
        serde_yaml::from_str(seed).expect("Seed must deserialize as a configuration document");
    if let Err(diagnostics) = validation::validate(&config) {
        panic!("Seed configuration is invalid:\n{}", diagnostics.join("\n"));
    }
}

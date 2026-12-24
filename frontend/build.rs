use leptos_i18n_build::{Config, TranslationsInfos};
use std::{error::Error, path::PathBuf};

/// Turns `locales/` into a typed module, so a missing key fails the build.
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");

    let translations = TranslationsInfos::parse(Config::new("pt-BR")?)?;
    translations.emit_diagnostics();
    translations.rerun_if_locales_changed();

    let out_dir = std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    translations.generate_i18n_module(PathBuf::from(out_dir).join("i18n"))?;
    Ok(())
}

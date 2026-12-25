use leptos_i18n_build::{Config, ParseOptions, TranslationsInfos};
use std::{error::Error, path::PathBuf};

/// Turns `locales/` into a typed module, so a missing key fails the build.
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");

    // For words with values in them where only text will do, such as a name for VoiceOver.
    let options = ParseOptions::default().interpolate_display(true);
    let config = Config::new("pt-BR")?.parse_options(options);
    let translations = TranslationsInfos::parse(config)?;
    translations.emit_diagnostics();
    translations.rerun_if_locales_changed();

    let out_dir = std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    translations.generate_i18n_module(PathBuf::from(out_dir).join("i18n"))?;
    Ok(())
}

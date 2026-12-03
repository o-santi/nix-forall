use std::path::PathBuf;

use nix_for_rust::settings::NixSettings;
use nix_for_rust::flakes::{FetchersSettings, FlakeLockFlags, FlakeRefSettings, FlakeSettings};
use nix_for_rust::term::Repr;

pub fn main() -> anyhow::Result<()> {
  use nix_for_rust::settings::NixSettings;
  
  let mut state = NixSettings::default()
    // .with_setting("experimental-features", "flakes")
    .with_default_store()?;
  let val = state.eval_string("{}", PathBuf::from("."))?;
  println!("{}", val.repr()?);
  Ok(())
}

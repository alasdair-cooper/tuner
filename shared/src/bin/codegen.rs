use std::path::PathBuf;

use crux_core::type_generation::facet::{Config, TypeRegistry};
use tuner_core::Tuner;

fn main() -> anyhow::Result<()> {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("usage: codegen <output-directory>"))?;
    let registry = TypeRegistry::new().register_app::<Tuner>()?.build()?;
    let config = Config::builder("alasdaircooper.tuner", &output).build();
    registry.kotlin(&config)?;
    Ok(())
}

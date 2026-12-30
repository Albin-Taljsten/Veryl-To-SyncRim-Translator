use std::{fs::File, io::{BufWriter, Write}, path::{Path}};

use veryl_analyzer::ir::Module;

pub fn write_mod_file(modules: &Vec<Module>, output_dir: impl AsRef<Path>) -> std::io::Result<()> {
    let path = output_dir.as_ref().join("mod.rs");
    let mut writer = BufWriter::new(File::create(path)?);

    for module in modules {
        let name = module.name.to_string();
        writeln!(writer, "#[path = \"{name}.rs\"]")?;
        writeln!(writer, "mod {name};")?;
    }

    writeln!(writer)?;

    for module in modules {
        let name = module.name.to_string();
        writeln!(writer, "pub use {name}::*;")?;
    }

    writer.flush()?;
    Ok(())
}
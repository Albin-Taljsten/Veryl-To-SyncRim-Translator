use std::{fs::File, io::{BufWriter, Write}, path::Path};
use veryl_analyzer::ir::{Module, VarKind};

pub fn write_comp_hash_maps(modules: &Vec<Module>, output_dir: impl AsRef<Path>) -> std::io::Result<()> {
    let path = output_dir.as_ref().join("get_component.rs");
    let mut writer = BufWriter::new(File::create(path)?);

    writeln!(writer, "use std::collections::HashMap;")?;
    writeln!(writer, "use syncrim::common::Component;")?;
    writeln!(writer, "use syncrim::common::Input;")?;
    writeln!(writer, "use super::*;")?;

    writeln!(writer)?;

    writeln!(writer, "pub fn get_component(id: &str) -> Option<Box<dyn Component>> {{")?;
    writeln!(writer, "    let mut components: HashMap<String, Box<dyn Component>> = HashMap::new();")?;
    for module in modules {
        let name = module.name.to_string();
        writeln!(writer, "    components.insert({name}, Box::new({name} {{")?;
        writeln!(writer, "        id: {name}.to_lowercase(),")?;
        writeln!(writer, "        pos: (0, 0),")?;
        for (count, port) in module.ports.iter().enumerate() {
            let Some(variable) = module.variables.get(port.1) else { // port.1 is the variable id
                continue;
            };

            if variable.kind != VarKind::Input {
                continue;
            }

            writeln!(
                writer, 
                "        {}: Input::new(\"po{}\", \"out\")", 
                port.0.to_string(), // port.0 is the port name
                count + 1
            )?;
        }
        writeln!(writer, "    }}));")?;
    }
    writeln!(writer, "    components.remove(id)")?;
    writeln!(writer, "}}")?;

    writer.flush()?;
    Ok(())
}
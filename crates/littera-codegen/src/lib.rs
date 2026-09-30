use littera_ir::{Block, Module, Value};

pub fn generate_rust(module: &Module) -> String {
    let mut out = String::from("use std::io::{self, Write};\n\nfn main() {\n");
    for function in &module.functions {
        for block in &function.blocks {
            match block {
                Block::Print(Value::Text(v)) => out.push_str(&format!("    println!({:?});\n", v)),
                Block::Print(Value::Name(v)) => out.push_str(&format!("    println!(\"{{}}\", {});\n", v)),
                Block::ReadLine { target, prompt } => {
                    out.push_str(&format!("    println!({:?});\n", prompt));
                    out.push_str("    print!(\"> "); io::stdout().flush().unwrap();\n");
                    out.push_str(&format!("    let mut {target} = String::new();\n"));
                    out.push_str(&format!("    io::stdin().read_line(&mut {target}).unwrap();\n"));
                    out.push_str(&format!("    let {target} = {target}.trim().to_string();\n"));
                }
            }
        }
    }
    out.push_str("}\n");
    out
}
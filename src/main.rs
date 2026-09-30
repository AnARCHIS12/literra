use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { usage(); std::process::exit(2); }

    match args[0].as_str() {
        "--version" | "-V" => println!("Littéra 0.1.0"),
        "vérifier" | "verifier" => {
            if args.len() != 2 { usage(); std::process::exit(2); }
            match load(&args[1]) {
                Ok(program) => match littera_semantics::analyze(&program) {
                    Ok(_) => println!("Programme valide : {}.", program.name),
                    Err(e) => { eprintln!("Erreur Littéra : {}", e.message); std::process::exit(1); }
                },
                Err(e) => { eprintln!("Erreur Littéra : {e}"); std::process::exit(1); }
            }
        }
        "compiler" | "construire" => {
            if args.len() != 2 && !(args.len() == 4 && args[2] == "--sortie") {
                usage(); std::process::exit(2);
            }
            let output = if args.len() == 4 { Some(args[3].clone()) } else { None };
            if let Err(e) = build(&args[1], output) {
                eprintln!("Erreur Littéra : {e}"); std::process::exit(1);
            }
        }
        _ => { usage(); std::process::exit(2); }
    }
}

fn usage() {
    println!("Littéra 0.1.0");
    println!("  littera vérifier <programme.lit>");
    println!("  littera construire <programme.lit>");
    println!("  littera compiler <programme.lit> --sortie <nom>");
}

fn load(path: &str) -> Result<littera_ast::Program, String> {
    let source = fs::read_to_string(path).map_err(|e| format!("Impossible de lire {path} : {e}"))?;
    littera_parser::parse(&source).map_err(|e| format!("ligne {} : {}", e.line, e.message))
}

fn build(path: &str, requested: Option<String>) -> Result<(), String> {
    let program = load(path)?;
    littera_semantics::analyze(&program).map_err(|e| e.message)?;
    let ir = littera_ir::lower(&program);
    let rust = littera_codegen::generate_rust(&ir);
    let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("programme");
    let dir = Path::new(".littera");
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let generated = dir.join(format!("{stem}.rs"));
    fs::write(&generated, rust).map_err(|e| e.to_string())?;
    let output = requested.unwrap_or_else(|| stem.to_string());
    let status = std::process::Command::new("rustc")
        .arg("--edition=2021").arg(&generated).arg("-O").arg("-o").arg(&output)
        .status().map_err(|e| format!("rustc est indisponible : {e}"))?;
    if !status.success() { return Err("le backend natif a échoué.".into()); }
    println!("Programme compilé : {output}");
    Ok(())
}

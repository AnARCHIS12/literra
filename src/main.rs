use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
enum Statement {
    Display(String),
    Ask { question: String, variable: String },
}

#[derive(Debug, Clone)]
struct Program {
    name: String,
    statements: Vec<Statement>,
}

#[derive(Debug)]
struct LitError {
    line: usize,
    source: String,
    message: String,
}

impl LitError {
    fn new(line: usize, source: &str, message: impl Into<String>) -> Self {
        Self { line, source: source.to_string(), message: message.into() }
    }

    fn print(&self) {
        if self.line > 0 {
            eprintln!("Erreur Littéra à la ligne {}.", self.line);
        }
        eprintln!("  {}", self.message);
        if !self.source.is_empty() {
            eprintln!("\n  {}", self.source);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        usage();
        std::process::exit(2);
    }

    match args[0].as_str() {
        "--version" | "-V" => println!("Littéra 0.1.0"),
        "vérifier" | "verifier" => {
            if args.len() != 2 {
                usage();
                std::process::exit(2);
            }

            match compile_source(&args[1]) {
                Ok(program) => println!(
                    "Programme valide : {} ({} action(s)).",
                    program.name,
                    program.statements.len()
                ),
                Err(error) => {
                    error.print();
                    std::process::exit(1);
                }
            }
        }
        "construire" => {
            if args.len() != 2 {
                usage();
                std::process::exit(2);
            }

            if let Err(error) = build(&args[1], None) {
                error.print();
                std::process::exit(1);
            }
        }
        "compiler" => {
            if args.len() < 2 {
                usage();
                std::process::exit(2);
            }

            let output = if args.len() == 4 && args[2] == "--sortie" {
                Some(args[3].clone())
            } else if args.len() == 2 {
                None
            } else {
                usage();
                std::process::exit(2);
            };

            if let Err(error) = build(&args[1], output) {
                error.print();
                std::process::exit(1);
            }
        }
        _ => {
            usage();
            std::process::exit(2);
        }
    }
}

fn usage() {
    println!("Littéra 0.1.0");
    println!("  littera vérifier <programme.lit>");
    println!("  littera construire <programme.lit>");
    println!("  littera compiler <programme.lit> [--sortie <nom>]");
}

fn compile_source(path: &str) -> Result<Program, LitError> {
    let source = fs::read_to_string(path).map_err(|error| {
        LitError::new(0, path, format!("Impossible de lire le fichier : {error}"))
    })?;

    parse(&source)
}

fn build(path: &str, requested_output: Option<String>) -> Result<(), LitError> {
    let program = compile_source(path)?;
    let rust = generate_rust(&program);

    let stem = Path::new(path)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("programme");

    let output_name = requested_output.unwrap_or_else(|| stem.to_string());
    let build_dir = PathBuf::from(".littera");

    fs::create_dir_all(&build_dir).map_err(|error| {
        LitError::new(0, path, format!("Impossible de créer le répertoire .littera : {error}"))
    })?;

    let generated = build_dir.join(format!("{stem}.rs"));

    fs::write(&generated, rust).map_err(|error| {
        LitError::new(0, path, format!("Impossible d’écrire le programme généré : {error}"))
    })?;

    let status = Command::new("rustc")
        .arg("--edition=2021")
        .arg(&generated)
        .arg("-O")
        .arg("-o")
        .arg(&output_name)
        .status()
        .map_err(|error| {
            LitError::new(
                0,
                path,
                format!("rustc est nécessaire pour le backend natif : {error}"),
            )
        })?;

    if !status.success() {
        return Err(LitError::new(
            0,
            path,
            "Le backend natif n’a pas réussi à compiler le programme généré.",
        ));
    }

    println!("Programme compilé : {}", output_name);
    Ok(())
}

fn parse(source: &str) -> Result<Program, LitError> {
    let mut app_name = None;
    let mut statements = Vec::new();
    let mut started = false;

    for (index, raw) in source.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();

        if line.is_empty() {
            continue;
        }

        if app_name.is_none() {
            if let Some(name) = quoted_after(line, "application") {
                app_name = Some(name);
                continue;
            }

            return Err(LitError::new(
                line_no,
                raw,
                "Le programme doit commencer par une déclaration application suivie de son nom.",
            ));
        }

        if starts_with_ignore_case(line, "Lorsque l’application commence")
            || starts_with_ignore_case(line, "Lorsque l'application commence")
        {
            started = true;
            continue;
        }

        if !started {
            return Err(LitError::new(
                line_no,
                raw,
                "Cette phrase arrive avant le début du programme.",
            ));
        }

        let line = trim_sentence(line);

        if let Some(text) = quoted_after(&line, "elle affiche") {
            statements.push(Statement::Display(text));
            continue;
        }

        if let Some((question, variable)) = parse_ask(&line) {
            statements.push(Statement::Ask { question, variable });
            continue;
        }

        return Err(LitError::new(
            line_no,
            raw,
            "Je ne comprends pas cette phrase. Utilisez une action d’affichage ou une demande de réponse.",
        ));
    }

    let name = app_name.ok_or_else(|| {
        LitError::new(1, "", "Aucune déclaration d’application n’a été trouvée.")
    })?;

    if statements.is_empty() {
        return Err(LitError::new(
            1,
            "",
            "L’application ne contient aucune action.",
        ));
    }

    Ok(Program { name, statements })
}

fn parse_ask(line: &str) -> Option<(String, String)> {
    let prefix = "elle demande";

    if !starts_with_ignore_case(line, prefix) {
        return None;
    }

    let rest = line[prefix.len()..].trim_start();
    let question = extract_first_quoted(rest)?;
    let end = quoted_end(rest)?;
    let tail = rest[end..].trim();
    let marker = "et mémorise la réponse dans";

    if !starts_with_ignore_case(tail, marker) {
        return None;
    }

    let variable = extract_first_quoted(tail[marker.len()..].trim())?;
    Some((question, variable))
}

fn quoted_after(line: &str, prefix: &str) -> Option<String> {
    if !starts_with_ignore_case(line, prefix) {
        return None;
    }

    extract_first_quoted(line[prefix.len()..].trim())
}

fn extract_first_quoted(value: &str) -> Option<String> {
    let start = value.find('"')?;
    let rest = &value[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn quoted_end(value: &str) -> Option<usize> {
    let start = value.find('"')?;
    let end = value[start + 1..].find('"')?;
    Some(start + end + 2)
}

fn trim_sentence(value: &str) -> String {
    value
        .trim_end_matches(|character: char| matches!(character, '.' | ',' | ';'))
        .trim()
        .to_string()
}

fn starts_with_ignore_case(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .map(|part| part.eq_ignore_ascii_case(prefix))
        .unwrap_or(false)
}

fn rust_string(value: &str) -> String {
    let mut output = String::from("\"");

    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            _ => output.push(character),
        }
    }

    output.push('"');
    output
}

fn identifier(value: &str) -> String {
    let mut output: String = value
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();

    if output.is_empty() {
        output.push_str("valeur");
    }

    if output
        .chars()
        .next()
        .map(|character| character.is_ascii_digit())
        .unwrap_or(false)
    {
        output.insert(0, '_');
    }

    output
}

fn generate_rust(program: &Program) -> String {
    let mut output = String::from("use std::io::{self, Write};\n\nfn main() {\n");

    for statement in &program.statements {
        match statement {
            Statement::Display(text) => {
                let mut format_string = String::new();
                let mut arguments = Vec::new();
                let mut rest = text.as_str();

                while let Some(start) = rest.find('{') {
                    format_string.push_str(&rest[..start]);
                    let after = &rest[start + 1..];

                    if let Some(end) = after.find('}') {
                        let name = after[..end].trim();

                        if !name.is_empty()
                            && name.chars().all(|character| {
                                character.is_alphanumeric() || character == '_'
                            })
                        {
                            let name = identifier(name);
                            format_string.push('{');
                            format_string.push_str(&name);
                            format_string.push('}');
                            arguments.push(name);
                            rest = &after[end + 1..];
                            continue;
                        }
                    }

                    format_string.push('{');
                    rest = after;
                }

                format_string.push_str(rest);

                if arguments.is_empty() {
                    output.push_str(&format!(
                        "    println!({});\n",
                        rust_string(&format_string)
                    ));
                } else {
                    let names = arguments
                        .iter()
                        .map(|name| format!("{name} = {name}"))
                        .collect::<Vec<_>>()
                        .join(", ");

                    output.push_str(&format!(
                        "    println!({}; {});\n",
                        rust_string(&format_string),
                        names
                    ));
                }
            }

            Statement::Ask { question, variable } => {
                let variable = identifier(variable);

                output.push_str(&format!(
                    "    println!({});\n",
                    rust_string(question)
                ));
                output.push_str(
                    "    print!(\"> \"); io::stdout().flush().expect(\"échec de l’affichage\");\n",
                );
                output.push_str(&format!(
                    "    let mut {variable} = String::new();\n"
                ));
                output.push_str(&format!(
                    "    io::stdin().read_line(&mut {variable}).expect(\"échec de la lecture\");\n"
                ));
                output.push_str(&format!(
                    "    let {variable} = {variable}.trim().to_string();\n"
                ));
            }
        }
    }

    output.push_str("}\n");
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_display() {
        let program = parse(
            "application \"Bonjour\"\n\nLorsque l’application commence,\nelle affiche \"Bonjour !\".",
        )
        .unwrap();

        assert_eq!(program.name, "Bonjour");
        assert_eq!(
            program.statements,
            vec![Statement::Display("Bonjour !".into())]
        );
    }

    #[test]
    fn parse_input() {
        let program = parse(
            "application \"Test\"\n\nLorsque l’application commence,\nelle demande \"Nom ?\" et mémorise la réponse dans \"nom\".\nelle affiche \"Bonjour, {nom} !\".",
        )
        .unwrap();

        assert_eq!(program.statements.len(), 2);
    }

    #[test]
    fn reject_unknown_sentence() {
        assert!(
            parse("application \"Test\"\n\nLorsque l’application commence,\nelle fait quelque chose.")
                .is_err()
        );
    }
}

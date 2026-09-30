use littera_ast::BinaryOperator;
use littera_ir::{Block, Function, Module, Value};
use littera_types::Type;

pub fn generate_rust(module: &Module) -> String {
    let mut out = String::from("use std::io::{self, Write};\nuse std::collections::{HashMap, BTreeSet};\n\n");

    for structure in &module.structures {
        out.push_str(&format!("struct {} {{\n", structure.name));
        for (name, ty) in &structure.fields {
            out.push_str(&format!("    {}: {},\n", name, rust_type(ty)));
        }
        out.push_str("}\n\n");
    }

    for function in &module.functions {
        generate_function(&mut out, function);
    }

    if module.functions.iter().any(|f| f.name == "demarrage") {
        out.push_str("fn main() { demarrage(); }\n");
    }

    out
}

fn generate_function(out: &mut String, function: &Function) {
    let params = function.parameters.iter()
        .map(|(name, ty)| format!("{name}: {}", rust_type(ty)))
        .collect::<Vec<_>>()
        .join(", ");
    let return_suffix = if function.return_type == Type::Vide {
        String::new()
    } else {
        format!(" -> {}", rust_type(&function.return_type))
    };

    out.push_str(&format!("fn {}({params}){return_suffix} {{\n", function.name));
    for block in &function.blocks {
        generate_block(out, block, 1);
    }
    out.push_str("}\n\n");
}

fn generate_block(out: &mut String, block: &Block, depth: usize) {
    let i = "    ".repeat(depth);
    match block {
        Block::Print(v) => out.push_str(&format!("{i}println!(\"{{}}\", {});\n", expr(v))),
        Block::ReadLine { target, prompt } => {
            out.push_str(&format!("{i}println!(\"{{}}\", {});\n", expr(prompt)));
            out.push_str(&format!("{i}print!(\"> \");\n{i}io::stdout().flush().unwrap();\n"));
            out.push_str(&format!("{i}let mut {target} = String::new();\n"));
            out.push_str(&format!("{i}io::stdin().read_line(&mut {target}).unwrap();\n"));
            out.push_str(&format!("{i}let {target} = {target}.trim().to_string();\n"));
        }
        Block::Let { target, value } => out.push_str(&format!("{i}let mut {target} = {};\n", expr(value))),
        Block::Assign { target, value } => out.push_str(&format!("{i}{target} = {};\n", expr(value))),
        Block::Return(Some(v)) => out.push_str(&format!("{i}return {};\n", expr(v))),
        Block::Return(None) => out.push_str(&format!("{i}return;\n")),
        Block::Evaluate(v) => out.push_str(&format!("{i}let _ = {};\n", expr(v))),
        Block::If { condition, then_blocks, else_blocks } => {
            out.push_str(&format!("{i}if {} {{\n", expr(condition)));
            for b in then_blocks { generate_block(out, b, depth + 1); }
            out.push_str(&format!("{i}}}"));
            if !else_blocks.is_empty() {
                out.push_str(" else {\n");
                for b in else_blocks { generate_block(out, b, depth + 1); }
                out.push_str(&format!("{i}}}"));
            }
            out.push('\n');
        }
        Block::While { condition, blocks } => {
            out.push_str(&format!("{i}while {} {{\n", expr(condition)));
            for b in blocks { generate_block(out, b, depth + 1); }
            out.push_str(&format!("{i}}}\n"));
        }
        Block::ForEach { variable, collection, blocks } => {
            out.push_str(&format!("{i}for {variable} in {} {{\n", expr(collection)));
            for b in blocks { generate_block(out, b, depth + 1); }
            out.push_str(&format!("{i}}}\n"));
        }
    }
}

fn expr(value: &Value) -> String {
    match value {
        Value::Text(v) => format!("{v:?}"),
        Value::Integer(v) => v.to_string(),
        Value::Real(v) => v.clone(),
        Value::Boolean(v) => v.to_string(),
        Value::Name(v) => v.clone(),
        Value::Binary { left, operator, right } => {
            format!("({} {} {})", expr(left), op(operator), expr(right))
        }
        Value::Call { function, arguments } => {
            format!("{function}({})", arguments.iter().map(expr).collect::<Vec<_>>().join(", "))
        }
        Value::Field { object, name } => format!("{}.{}", expr(object), name),
    }
}

fn op(operator: &BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Add => "+",
        BinaryOperator::Subtract => "-",
        BinaryOperator::Multiply => "*",
        BinaryOperator::Divide => "/",
        BinaryOperator::Equal => "==",
        BinaryOperator::NotEqual => "!=",
        BinaryOperator::Less => "<",
        BinaryOperator::LessOrEqual => "<=",
        BinaryOperator::Greater => ">",
        BinaryOperator::GreaterOrEqual => ">=",
        BinaryOperator::And => "&&",
        BinaryOperator::Or => "||",
    }
}

fn rust_type(ty: &Type) -> String {
    match ty {
        Type::Texte => "String".into(),
        Type::Entier => "i64".into(),
        Type::Reel => "f64".into(),
        Type::Booleen => "bool".into(),
        Type::Octets => "Vec<u8>".into(),
        Type::Caractere => "char".into(),
        Type::Liste(inner) => format!("Vec<{}>", rust_type(inner)),
        Type::Ensemble(inner) => format!("BTreeSet<{}>", rust_type(inner)),
        Type::Dictionnaire(key, value) => format!("HashMap<{}, {}>", rust_type(key), rust_type(value)),
        Type::Option(inner) => format!("Option<{}>", rust_type(inner)),
        Type::Resultat(ok, error) => format!("Result<{}, {}>", rust_type(ok), rust_type(error)),
        Type::Fonction { .. } => "fn()".into(),
        Type::Structure(name) => name.clone(),
        Type::Inconnu => "()".into(),
        Type::Vide => "()".into(),
    }
}

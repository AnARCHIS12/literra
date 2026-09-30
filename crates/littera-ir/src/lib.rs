#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module { pub name: String, pub functions: Vec<Function> }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function { pub name: String, pub blocks: Vec<Block> }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Print(Value),
    ReadLine { target: String, prompt: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Name(String),
}

pub fn lower(program: &littera_ast::Program) -> Module {
    let mut function = Function { name: "demarrage".into(), blocks: Vec::new() };
    for item in &program.items {
        if let littera_ast::Item::Start(event) = item {
            for statement in &event.body {
                match statement {
                    littera_ast::Statement::Display(littera_ast::Expression::Text(v)) =>
                        function.blocks.push(Block::Print(Value::Text(v.clone()))),
                    littera_ast::Statement::Display(littera_ast::Expression::Name(v)) =>
                        function.blocks.push(Block::Print(Value::Name(v.0.clone()))),
                    littera_ast::Statement::Ask { question: littera_ast::Expression::Text(q), target } =>
                        function.blocks.push(Block::ReadLine { target: target.0.clone(), prompt: q.clone() }),
                    _ => {}
                }
            }
        }
    }
    Module { name: program.name.clone(), functions: vec![function] }
}
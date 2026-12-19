use std::io::{self, Write};

use crate::{
    diagnostic::Diagnostic,
    interpreter::{Interpreter, RuntimeError, Value},
    parse::Parser,
};

pub mod ast;
pub mod diagnostic;
pub mod interpreter;
pub mod parse;
pub mod sema;

pub enum EvaluationError {
    CompilationError(Vec<Diagnostic>),
    RuntimeError(RuntimeError),
}

pub fn evaluate(
    source: &str,
    filename: &str,
    interpreter: &mut Interpreter,
) -> Result<Value, EvaluationError> {
    let mut parser = Parser::new(&source, &filename);
    let ast = match parser.parse() {
        Ok(ast) => ast,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    let value = match interpreter.run(&ast) {
        Ok(value) => value,
        Err(err) => return Err(EvaluationError::RuntimeError(err)),
    };

    io::stdout().flush().unwrap();

    return Ok(value);
}

use core::error;

use crate::{
    diagnostic::Diagnostic,
    interpreter::{Interpreter, RuntimeError, Value},
    parse::Parser,
};

mod ast;
pub mod diagnostic;
pub mod interpreter;
mod parse;

pub enum EvaluationError {
    CompilationError(Vec<Diagnostic>),
    RuntimeError(RuntimeError),
}

pub fn evaluate(
    source: &str,
    filename: &str,
    silence_errors: bool,
) -> Result<Value, EvaluationError> {
    let mut parser = Parser::new(&source, &filename);
    let ast = match parser.parse() {
        Ok(ast) => ast,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    let mut interpreter = Interpreter::new(silence_errors);
    let value = match interpreter.run(&ast) {
        Ok(value) => value,
        Err(err) => return Err(EvaluationError::RuntimeError(err)),
    };

    return Ok(value);
}

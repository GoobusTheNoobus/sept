use std::{
    io::{self, Write},
    process,
};

use crate::{
    diagnostic::Diagnostic,
    interpreter::{Interpreter, RuntimeError, Value},
    parse::Parser,
    sema::Sema,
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
    let mut ast = match parser.parse() {
        Ok(ast) => ast,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    let mut sema = Sema::new(&filename);
    match sema.annotate(&mut ast) {
        Ok(_) => {}
        Err(err) => return Err(EvaluationError::CompilationError(err)),
    };

    let value = match interpreter.run(&ast) {
        Ok(value) => value,
        Err(err) => return Err(EvaluationError::RuntimeError(err)),
    };

    io::stdout().flush().unwrap();

    return Ok(value);
}

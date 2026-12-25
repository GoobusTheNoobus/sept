//! public library interface for parsing and evaluating sept source.

use crate::{diagnostic::Diagnostic, parse::parser::Parser, sema::analysis::Sema};

pub mod ast;
pub mod diagnostic;
pub mod parse;
pub mod sema;

pub enum EvaluationError {
    CompilationError(Vec<Diagnostic>),
}

/// parses, semantically analyzes, and evaluates sept source code.
pub fn evaluate(source: &str, filename: &str, sema: &mut Sema) -> Result<(), EvaluationError> {
    let mut parser = Parser::new(source, filename);
    let mut ast = match parser.parse() {
        Ok(ast) => ast,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    match sema.annotate(&mut ast) {
        Ok(_) => {}
        Err(err) => return Err(EvaluationError::CompilationError(err)),
    };

    Ok(())
}

//! public library interface for parsing and evaluating sept source.

use crate::{diagnostic::Diagnostic, parse::parser::Parser, sema::analysis::Sema};

pub mod ast;
pub mod codegen;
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

    let symbols = match sema.annotate(&mut ast) {
        Ok(symbols) => symbols,
        Err(err) => return Err(EvaluationError::CompilationError(err)),
    };

    // println!("{ast:#?}");

    let context = inkwell::context::Context::create();
    let mut codegen = codegen::generator::CodeGenerator::new(&context, filename);
    if let Err(err) = codegen.generate_code_for(&ast, &symbols) {
        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("code generation failed: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }
    if let Err(err) = codegen.verify() {
        println!("{}", codegen.to_string());
        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("generated invalid LLVM IR: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }

    println!("{}", codegen.to_string());

    Ok(())
}

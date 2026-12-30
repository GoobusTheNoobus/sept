//! public library interface for parsing and evaluating sept source.

use std::path::Path;
use std::process::Command;

use crate::{
    ast::program::ASTProgram, diagnostic::Diagnostic, parse::parser::Parser, sema::analysis::Sema,
};

use inkwell::{
    OptimizationLevel,
    passes::PassBuilderOptions,
    targets::{CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine},
};

pub mod ast;
pub mod cli;
pub mod codegen;
pub mod diagnostic;
pub mod parse;
pub mod sema;

/// Errors produced while parsing, analyzing, or generating code for Sept source.
#[derive(Debug, Clone, PartialEq)]
pub enum EvaluationError {
    CompilationError(Vec<Diagnostic>),
    LinkingError(String),
}

/// stop compilation after AST construction
pub fn ast(source: &str, filename: &str) -> Result<ASTProgram, Vec<Diagnostic>> {
    Parser::new(source, filename).parse()
}

/// parses, semantically analyzes, and generates native object code.
pub fn compile(
    source: &str,
    filename: &str,
    optimize: bool,
    print_ir: bool,
    output: Option<&str>,
) -> Result<std::path::PathBuf, EvaluationError> {
    let mut parser = Parser::new(source, filename);
    let mut ast = match parser.parse() {
        Ok(ast) => ast,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    let symbols = match Sema::new().annotate(&mut ast) {
        Ok(symbols) => symbols,
        Err(diagnostics) => return Err(EvaluationError::CompilationError(diagnostics)),
    };

    let context = inkwell::context::Context::create();
    let mut codegen = codegen::generator::CodeGenerator::new(&context, filename);
    if let Err(err) = codegen.generate_code(&ast, &symbols) {
        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("code generation failed: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }

    if let Err(err) = codegen.verify() {
        if print_ir {
            println!("{}", codegen);
        }

        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("generated invalid LLVM IR: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }

    Target::initialize_native(&InitializationConfig::default()).map_err(|err| {
        EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("failed to initialize native target: {err}"),
            filename,
            0,
            source.len(),
        )])
    })?;

    let triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&triple).map_err(|err| {
        EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("failed to select native target: {err}"),
            filename,
            0,
            source.len(),
        )])
    })?;

    let optimization_level = if optimize {
        OptimizationLevel::Default
    } else {
        OptimizationLevel::None
    };

    let target_machine = target
        .create_target_machine(
            &triple,
            &TargetMachine::get_host_cpu_name().to_string_lossy(),
            &TargetMachine::get_host_cpu_features().to_string_lossy(),
            optimization_level,
            RelocMode::Default,
            CodeModel::Default,
        )
        .ok_or_else(|| {
            EvaluationError::CompilationError(vec![Diagnostic::new(
                "failed to create native target machine".to_string(),
                filename,
                0,
                source.len(),
            )])
        })?;

    let module = codegen.module();
    module.set_triple(&triple);
    module.set_data_layout(&target_machine.get_target_data().get_data_layout());

    if optimize {
        module
            .run_passes("default<O3>", &target_machine, PassBuilderOptions::create())
            .map_err(|err| {
                EvaluationError::CompilationError(vec![Diagnostic::new(
                    format!("optimization failed: {err}"),
                    filename,
                    0,
                    source.len(),
                )])
            })?;
    }

    if print_ir {
        println!("{}", codegen);
    }

    let object = Path::new(filename).with_extension("o");
    target_machine
        .write_to_file(module, FileType::Object, &object)
        .map_err(|err| {
            EvaluationError::CompilationError(vec![Diagnostic::new(
                format!("failed to write object file '{}': {err}", object.display()),
                filename,
                0,
                source.len(),
            )])
        })?;

    let exe = if let Some(path) = output {
        Path::new(path).to_path_buf()
    } else {
        Path::new(filename).with_extension("").to_path_buf()
    };

    link(&object, &exe).map_err(|err| EvaluationError::LinkingError(err.to_string()))?;

    Ok(exe)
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

    let context = inkwell::context::Context::create();
    let mut codegen = codegen::generator::CodeGenerator::new(&context, filename);
    if let Err(err) = codegen.generate_code(&ast, &symbols) {
        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("code generation failed: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }
    if let Err(err) = codegen.verify() {
        println!("{}", codegen);
        return Err(EvaluationError::CompilationError(vec![Diagnostic::new(
            format!("generated invalid LLVM IR: {err}"),
            filename,
            0,
            source.len(),
        )]));
    }

    println!("{}", codegen);

    Ok(())
}

fn link(object: &Path, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let status = Command::new("clang")
        .arg(object)
        .arg("-o")
        .arg(output)
        .status()?;

    if !status.success() {
        return Err("linking failed".into());
    }

    Ok(())
}

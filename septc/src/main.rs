//! command-line entry point for the sept compiler.

use std::{fs, process::ExitCode};

use septc::{
    diagnostic::{RED, RESET},
    evaluate,
    sema::analysis::Sema,
};

/// runs the compiler command-line interface.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 1 {
        println!("usage: {} <filename> [OPTIONS]", args[0]);
        ExitCode::FAILURE
    } else {
        let filename = args[1].clone();
        let source = match fs::read_to_string(&filename) {
            Ok(source) => source,
            Err(_) => {
                septc::diagnostic::report_cli_error(&format!("cannot open file '{}'", filename));
                return ExitCode::FAILURE;
            }
        };

        match evaluate(&source, &filename, &mut Sema::new()) {
            Ok(_) => ExitCode::SUCCESS,
            Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                septc::diagnostic::report_compilation_error(&diagnostics, &source);
                println!(
                    "compiler message: {RED}{}{RESET}",
                    septc::diagnostic::pick_random_ragebait_message(),
                );
                ExitCode::FAILURE
            }
        }
    }
}

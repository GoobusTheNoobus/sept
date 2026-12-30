//! command-line entry point for the sept compiler.

use std::time::Instant;
use std::{fs, process::ExitCode};

use septc::{
    cli::{CLIOptions, print_help, print_usage, print_version},
    diagnostic::{RED, RESET},
};

/// runs the compiler command-line interface.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        print_usage();
        return ExitCode::FAILURE;
    }

    let options = CLIOptions::parse(&args);

    if options.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    if options.version {
        print_version();
        return ExitCode::SUCCESS;
    }

    if !options.unexpected.is_empty() {
        for arg in options.unexpected {
            septc::diagnostic::report_cli_error(&format!("unexpected argument '{}'", arg));
        }
        print_usage();
        return ExitCode::FAILURE;
    }

    let Some(filename) = options.file else {
        print_usage();
        return ExitCode::FAILURE;
    };

    let source = match fs::read_to_string(&filename) {
        Ok(source) => source,
        Err(err) => {
            septc::diagnostic::report_cli_error(&format!(
                "cannot open file '{}': {}",
                filename, err
            ));
            return ExitCode::FAILURE;
        }
    };

    if options.ast {
        match septc::ast(&source, &filename) {
            Ok(ast) => {
                println!("{ast:#?}");
                ExitCode::SUCCESS
            }
            Err(diagnostics) => {
                septc::diagnostic::report_compilation_error(&diagnostics, &source);
                ExitCode::FAILURE
            }
        }
    } else {
        let start = Instant::now();
        match septc::compile(
            &source,
            &filename,
            options.optimize,
            options.ir,
            options.output.as_deref(),
        ) {
            Ok(output) => {
                let elapsed = start.elapsed();
                println!("Compilation finished with 0 errors in {:4?}s", elapsed);
                println!("Wrote to output file '{}'", output.display());
                ExitCode::SUCCESS
            }
            Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                septc::diagnostic::report_compilation_error(&diagnostics, &source);
                println!(
                    "compiler message: {RED}{}{RESET}",
                    septc::diagnostic::pick_random_ragebait_message(),
                );
                ExitCode::FAILURE
            }
            Err(septc::EvaluationError::LinkingError(error)) => {
                septc::diagnostic::report_linking_error(&error);
                ExitCode::FAILURE
            }
        }
    }
}

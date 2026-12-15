use std::{fs, process::ExitCode};

use septc::{
    diagnostic::{RED, RESET},
    evaluate,
    interpreter::Interpreter,
};

fn repl() -> Result<(), ()> {
    println!("sept compiler interactive shell");
    println!("type :quit to exit this shell");

    let mut rl = match rustyline::DefaultEditor::new() {
        Ok(rl) => rl,
        Err(err) => {
            println!("failed to create rustyline::DefaultEditor {err}");
            return Err(());
        }
    };

    let mut last_prompt_is_interrupt = false;
    let mut interpreter = Interpreter::new();

    loop {
        let input = rl.readline("\x1b[90m>>>\x1b[0m ");

        match input {
            Ok(input) => {
                last_prompt_is_interrupt = false;

                if input.trim() == ":quit" {
                    break;
                }

                let input = input.trim_end().to_owned();
                let input = if !input.is_empty() && !input.ends_with(';') && !input.ends_with('}') {
                    format!("{input};")
                } else {
                    input
                };

                let value = match septc::evaluate(&input, "septcREPL", &mut interpreter) {
                    Ok(value) => value,
                    Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                        septc::diagnostic::report_compilation_error(&diagnostics, &input);
                        println!(
                            "compiler message: {RED}{}{RESET}",
                            septc::diagnostic::pick_random_ragebait_message(),
                        );
                        continue;
                    }
                    Err(septc::EvaluationError::RuntimeError(err)) => {
                        septc::diagnostic::report_runtime_error(&err, &input, "septcREPL");
                        println!(
                            "compiler message: {RED}{}{RESET}",
                            septc::diagnostic::pick_random_ragebait_message(),
                        );
                        continue;
                    }
                };

                if !matches!(value, septc::interpreter::Value::VoidType) {
                    println!("{value}");
                }
            }

            Err(rustyline::error::ReadlineError::Interrupted) => {
                if last_prompt_is_interrupt {
                    break;
                }

                println!("ctrl+c has been pressed, press again to quit!");
                last_prompt_is_interrupt = true;
            }

            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }

            Err(err) => {
                println!("{err}");
                return Err(());
            }
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 1 {
        match repl() {
            Ok(_) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        }
    } else {
        let filename = args[1].clone();
        let source = match fs::read_to_string(&filename) {
            Ok(source) => source,
            Err(_) => {
                septc::diagnostic::report_cli_error(&format!("cannot open file '{}'", filename));
                return ExitCode::FAILURE;
            }
        };

        match evaluate(&source, &filename, &mut Interpreter::new()) {
            Ok(_) => ExitCode::SUCCESS,
            Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                septc::diagnostic::report_compilation_error(&diagnostics, &source);
                println!(
                    "compiler message: {RED}{}{RESET}",
                    septc::diagnostic::pick_random_ragebait_message(),
                );
                ExitCode::FAILURE
            }
            Err(septc::EvaluationError::RuntimeError(err)) => {
                septc::diagnostic::report_runtime_error(&err, &source, "septcREPL");
                println!(
                    "compiler message: {RED}{}{RESET}",
                    septc::diagnostic::pick_random_ragebait_message(),
                );
                ExitCode::FAILURE
            }
        }
    }
}

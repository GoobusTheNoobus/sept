use std::process::ExitCode;

use septc::{
    diagnostic::report_compilation_error,
    interpreter::Interpreter,
    parse::{Lexer, Parser},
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
        let input = rl.readline(">>> ");

        match input {
            Ok(input) => {
                last_prompt_is_interrupt = false;

                if input.trim() == ":quit" {
                    break;
                }

                let value = match septc::evaluate(&input, "septcREPL", &mut interpreter) {
                    Ok(value) => value,
                    Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                        septc::diagnostic::report_compilation_error(&diagnostics, &input);
                        println!(
                            "compiler message: {}",
                            septc::diagnostic::pick_random_ragebait_message(),
                        );
                        continue;
                    }
                    Err(septc::EvaluationError::RuntimeError(err)) => {
                        septc::diagnostic::report_runtime_error(&err, &input, "septcREPL");
                        println!(
                            "compiler message: {}",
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
    match repl() {
        Ok(_) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

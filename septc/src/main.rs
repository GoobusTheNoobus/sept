use std::process::ExitCode;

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

    loop {
        let input = rl.readline(">>> ");

        match input {
            Ok(input) => {
                last_prompt_is_interrupt = false;

                if input.trim() == ":quit" {
                    break;
                }

                let value = match septc::evaluate(&input, "septcREPL") {
                    Ok(value) => value,
                    Err(septc::EvaluationError::CompilationError(diagnostics)) => {
                        septc::diagnostic::report_compilation_error(&diagnostics, &input);
                        continue;
                    }
                    Err(septc::EvaluationError::RuntimeError(err)) => {
                        septc::diagnostic::report_runtime_error(&err, &input, "septcREPL");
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

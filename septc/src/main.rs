mod ast;
mod diagnostic;
mod interpreter;
mod parse;

use std::process::ExitCode;

use crate::{diagnostic::report_compilation_error, interpreter::Value};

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

                let mut parser = parse::Parser::new(&input, "$REPL");
                let program = match parser.parse() {
                    Ok(tokens) => tokens,
                    Err(diagnostics) => {
                        report_compilation_error(&diagnostics, &input.clone());
                        continue;
                    }
                };

                let mut interpreter = interpreter::Interpreter::new();
                let last_value = match interpreter.run(&program) {
                    Ok(value) => value,
                    Err(_) => {
                        continue;
                    }
                };

                if !matches!(last_value, Value::VoidType) {
                    println!("{last_value}");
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

mod diagnostic;
mod parse;

use rustyline::error;
use std::process::ExitCode;

use crate::diagnostic::report;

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

                let mut lexer = parse::Lexer::new(input.clone(), String::from("$REPL"));
                let tokens = match lexer.lex() {
                    Ok(tokens) => tokens,
                    Err(diagnostics) => {
                        report(&diagnostics, &input.clone());
                        continue;
                    }
                };

                println!("{:#?}", tokens);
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

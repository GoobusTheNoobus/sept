use std::cmp::{max, min};

use crate::interpreter::{RuntimeError, RuntimeErrorKind};

pub const RED: &str = "\x1b[31m";
pub const BLUE: &str = "\x1b[34m";
pub const LIGHT_GRAY: &str = "\x1b[37m";
pub const GRAY: &str = "\x1b[90m";
pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";

pub struct Diagnostic {
    message: String,
    filename: String,
    start: usize,
    end: usize,
}

impl Diagnostic {
    pub fn new(message: String, filename: &str, start: usize, end: usize) -> Self {
        Self {
            message,
            filename: String::from(filename),
            start,
            end,
        }
    }
}

pub fn report_cli_error(message: &str) {
    println!("{BOLD}{RED}error{RESET}: {BLUE}{message}{RESET}");
}

pub fn report_compilation_error(diagnostics: &[Diagnostic], source: &str) {
    for d in diagnostics {
        emit_diagnostic(&d.message, &d.filename, d.start, d.end, source);
    }
}

pub fn report_runtime_error(err: &RuntimeError, source: &str, filename: &str) {
    let message = match &err.kind {
        RuntimeErrorKind::DivisionByZero => "cannot divide by 0".to_string(),
        RuntimeErrorKind::UnknownName { name } => format!("unknown name '{}'", name),
        RuntimeErrorKind::AlreadyDefinedName { name } => {
            format!(
                "name '{}' has already been defined in the current scope",
                name
            )
        }
        RuntimeErrorKind::MutatingConstant { name } => {
            format!("cannot change immutable '{}'", name)
        }
        RuntimeErrorKind::UnsupportedBinaryOperation { op } => {
            format!("unsupported binary operation '{op}' of given operands")
        }
        RuntimeErrorKind::UnsupportedUnaryOperation { op } => {
            format!("unsuppored unary operation '{op}' of given operand")
        }
        RuntimeErrorKind::UnsupportedType { name } => {
            format!("type '{name}' is not supported here")
        }
    };

    emit_diagnostic(&message, filename, err.start, err.end, source);
}

fn emit_diagnostic(message: &str, filename: &str, start: usize, end: usize, source: &str) {
    let (start_row, start_col) = get_location(source, start);
    let clamped_end = max(
        end.min(source.len()),
        min(start.saturating_add(1), source.len()),
    );
    let (end_row, _) = get_location(source, clamped_end.saturating_sub(1));

    println!("{BOLD}{RED}error{RESET}: {LIGHT_GRAY}{message}{RESET}");
    println!("... at [ {BOLD}{filename}:{start_row}:{start_col}{RESET} ]\n");

    let total_lines = source.split('\n').count();
    print_error_site(source, start_row, end_row, total_lines);
    println!();
}

fn print_error_site(source: &str, start_row: usize, end_row: usize, total_lines: usize) {
    if source.is_empty() {
        return;
    }

    let gutter_width = max(end_row.min(total_lines).to_string().len(), 3);

    for (idx, line_text) in source.split('\n').enumerate() {
        let line_num = idx + 1;

        if line_num >= start_row && line_num <= end_row {
            println!(
                "{GRAY}{line_num:>width$} | {RESET}{line_text}",
                width = gutter_width
            );
        }

        if line_num > end_row {
            break;
        }
    }
}

fn get_location(source: &str, location: usize) -> (usize, usize) {
    let clamped = min(location, source.len());
    let mut row = 1;
    let mut col = 1;

    for (idx, ch) in source.char_indices() {
        if idx >= clamped {
            break;
        }
        if ch == '\n' {
            row += 1;
            col = 1;
        } else {
            col += 1;
        }
    }

    (row, col)
}

pub fn pick_random_ragebait_message() -> &'static str {
    let messages = [
        "never code again",
        "my cat walked accross the keyboard and made a more valid program than you",
        "go back to scratch lil bro",
        "go back to playing roblox lil bro",
        "im telling a trusted adult :C",
        "my grandma writes better code than you btw",
        "my DEAD grandma writes better code than you btw",
        "ts is not the wind vro",
        "even claude can't fix your code",
        "even the big gpt can't fix your code",
        "even grok can't fix your code",
        "I would insult your code but it does it for me already",
    ];

    messages[rand::random_range(0..messages.len())]
}

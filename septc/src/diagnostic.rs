use crate::interpreter::{RuntimeError, RuntimeErrorKind};

/// represents an error/diagnostic
pub struct Diagnostic {
    message: String,

    // location indicator
    filename: String,
    start: usize,
    end: usize,
}

impl Diagnostic {
    pub fn new(message: String, filename: &str, start: usize, end: usize) -> Self {
        Self {
            message: message,
            filename: String::from(filename),
            start,
            end,
        }
    }
}

// reports errors that were found during compilation
pub fn report_compilation_error(diagnostics: &[Diagnostic], source: &str) {
    diagnostics.iter().for_each(|d| {
        ariadne::Report::build(
            ariadne::ReportKind::Error,
            (d.filename.as_str(), d.start..d.end),
        )
        .with_config(ariadne::Config::default().with_color(true))
        .with_message(&d.message)
        .with_label(
            ariadne::Label::new((d.filename.as_str(), d.start..d.end)).with_message(&d.message),
        )
        .finish()
        .eprint((d.filename.as_str(), ariadne::Source::from(source)))
        .unwrap();
    });
}

// reports an error found at runtime
pub fn report_runtime_error(err: &RuntimeError, source: &str, filename: &str) {
    let message: String;
    match &err.kind {
        RuntimeErrorKind::DivisionByZero => {
            message = "cannot divide by 0".to_string();
        }
        RuntimeErrorKind::UnknownName { name } => {
            message = format!("unknown name '{}'", name);
        }
        RuntimeErrorKind::AlreadyDefinedName { name } => {
            message = format!(
                "name '{}' has already been defined in the current scope",
                name
            );
        }
    }

    ariadne::Report::build(
        ariadne::ReportKind::Error,
        (filename.to_string(), err.start..err.end),
    )
    .with_config(ariadne::Config::default().with_color(true))
    .with_message(&message)
    .with_label(
        ariadne::Label::new((filename.to_string(), err.start..err.end)).with_message(&message),
    )
    .finish()
    .eprint((filename.to_string(), ariadne::Source::from(source)))
    .unwrap();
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

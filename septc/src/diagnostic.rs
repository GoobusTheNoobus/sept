use crate::interpreter::RuntimeError;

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

pub fn report_runtime_error(
    err: &RuntimeError,
    start: usize,
    end: usize,
    filename: &str,
    source: &str,
) {
    match err {
        RuntimeError::DivisionByZero => {
            let message = "cannot divide by 0";

            ariadne::Report::build(
                ariadne::ReportKind::Error,
                (filename.to_string(), start..end),
            )
            .with_config(ariadne::Config::default().with_color(true))
            .with_message(&message)
            .with_label(
                ariadne::Label::new((filename.to_string(), start..end)).with_message(&message),
            )
            .finish()
            .eprint((filename.to_string(), ariadne::Source::from(source)))
            .unwrap();
        }
    }
}

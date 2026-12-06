pub struct Diagnostic {
    message: String,

    // location indicator
    filename: String,
    start: usize,
    end: usize,
}

impl Diagnostic {
    pub fn new(message: std::fmt::Arguments, filename: &str, start: usize, end: usize) -> Self {
        Self {
            message: message.to_string(),
            filename: String::from(filename),
            start,
            end,
        }
    }
}

pub fn report(diagnostics: &[Diagnostic], source: &str) {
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

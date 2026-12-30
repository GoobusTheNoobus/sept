//! a little helper module for command line interactions
//!
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// prints usage if user gives no command line arguments aside from executable
pub fn print_usage() {
    println!("Sept Compiler 'septc' {VERSION}\n");
    println!("Usage: \n    septc [OPTIONS...] <file_to_compile.sept>\n");
    println!("Run with the --help option for more info :D");
}

/// prints help
pub fn print_help() {
    println!("Sept Compiler 'septc' {VERSION}\n");
    println!("Usage: \n    septc [OPTIONS...] <file_to_compile.sept>\n");
    println!("Options:");
    println!("  --help, -h      print help message");
    println!("  --version, -v   print version");
    println!("  --ast           print the abstract syntax tree into stdout");
    println!("  --ir            print the LLVM intermediate representation into stdout");
    println!("  --optimize      compile with optimization\n");
    println!("  --output, -o    compile to a certain executable name\n");
    println!("Currently, combining shorthand arguments like `-hv` doesn't work yet.");
    println!("That's basically it, bye! :D");
}

/// prints version. I'm an over commenter, I know.
pub fn print_version() {
    println!("Sept Compiler 'septc' {VERSION}\n");
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CLIOptions {
    pub version: bool,
    pub help: bool,
    pub ast: bool,
    pub ir: bool,
    pub optimize: bool,
    pub output: Option<String>,

    pub file: Option<String>,
    pub unexpected: Vec<String>,
}

impl CLIOptions {
    pub fn parse(args: &[String]) -> Self {
        let mut opt = Self {
            version: false,
            help: false,
            output: None,
            ast: false,
            ir: false,
            optimize: false,
            file: None,
            unexpected: Vec::new(),
        };

        let mut output = false;

        for arg in args {
            if output {
                opt.output = Some(arg.clone());
                output = false;
                continue;
            }

            if arg == "-v" || arg == "--version" {
                opt.version = true;
            } else if arg == "-h" || arg == "--help" {
                opt.help = true;
            } else if arg == "--ast" {
                opt.ast = true;
            } else if arg == "--ir" {
                opt.ir = true;
            } else if arg == "--optimize" {
                opt.optimize = true;
            } else if arg == "--output" || arg == "-o" {
                output = true;
            } else if arg.starts_with('-') {
                opt.unexpected.push(arg.clone());
            } else if opt.file.is_none() {
                opt.file = Some(arg.clone());
            } else {
                opt.unexpected.push(arg.clone());
            }
        }

        opt
    }
}

//! ast program container and construction utilities.

use super::ASTNode;

#[derive(Debug, Clone, Default)]
pub struct ASTProgram {
    pub nodes: Vec<ASTNode>,
    pub filename: String,
    pub source: String,
}

impl ASTProgram {
    /// creates an empty AST program for a source file.
    pub fn new(filename: &str, source: &str) -> Self {
        Self {
            nodes: Vec::new(),
            filename: filename.to_string(),
            source: source.to_string(),
        }
    }
}

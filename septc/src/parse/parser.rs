//! recursive-descent parser for constructing sept ast programs.

use crate::ast::program::ASTProgram;
use crate::diagnostic::Diagnostic;
use crate::parse::{
    lexer::Lexer,
    token::{Token, TokenKind},
};

/// component that turns a token list into an abstract syntax tree
pub struct Parser {
    pub(super) source: String,
    pub(super) tokens: Vec<Token>,
    pub(super) pos: usize,

    pub(super) diagnostics: Vec<Diagnostic>,
    pub(super) filename: String,

    current_node_id: usize,
}

impl Parser {
    /// creates a parser for source text and filename.
    pub fn new(source: &str, filename: &str) -> Self {
        let mut lexer = Lexer::new(source, filename);
        match lexer.lex() {
            Ok(tokens) => Self {
                source: source.to_string(),
                tokens,
                pos: 0,
                diagnostics: Vec::new(),
                filename: String::from(filename),
                current_node_id: 0,
            },
            Err(diagnostics) => Self {
                source: source.to_string(),
                tokens: Vec::new(),
                pos: 0,
                diagnostics,
                filename: String::from(filename),
                current_node_id: 67,
            },
        }
    }

    /// parses the complete source into an ast program.
    pub fn parse(&mut self) -> Result<ASTProgram, Vec<Diagnostic>> {
        if !self.diagnostics.is_empty() {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        let mut ast = ASTProgram::new(&self.filename, &self.source);

        while !self.end() {
            let stm = self.parse_statement();

            ast.nodes.push(stm);
        }

        if !self.diagnostics.is_empty() {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        Ok(ast)
    }

    /// returns the next ast node identifier.
    pub(super) fn next_id(&mut self) -> usize {
        self.current_node_id += 1;
        self.current_node_id - 1
    }

    /// reports whether the token stream is exhausted.
    pub(super) fn end(&self) -> bool {
        self.peek().kind == TokenKind::EndOfFile
    }

    /// peeks at the current token.
    pub(super) fn peek(&self) -> Token {
        if self.pos >= self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos].clone()
    }

    /// peeks at the token before this one.
    pub(super) fn peek_previous(&self) -> Option<Token> {
        if self.pos >= self.tokens.len() {
            // return end of file
            return Some(self.tokens[self.tokens.len()].clone());
        }

        if self.pos == 0 {
            // return std::nullopt but rust
            None
        } else {
            Some(self.tokens[self.pos - 1].clone())
        }
    }

    /// peeks at a token relative to the current position.
    #[allow(dead_code)]
    pub(super) fn peek_offset(&self, offset: usize) -> Token {
        if self.pos + offset > self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos + offset].clone()
    }

    /// reports a diagnostic if a semicolon is missing.
    pub(super) fn expect_semicolon(&mut self) {
        self.expect(TokenKind::Semicolon, "';'");
    }

    /// consumes and returns the current token.
    pub(super) fn next(&mut self) -> Token {
        self.pos += 1;
        self.tokens[self.pos - 1].clone()
    }

    /// consumes multiple tokens starting at the cursor.
    #[allow(dead_code)]
    pub(super) fn next_multiple(&mut self, offset: usize) {
        self.pos += offset;
    }

    /// requires a token of the specified kind and text.
    pub(super) fn expect(&mut self, kind: TokenKind, text: &str) {
        if self.peek().kind == kind {
            self.next();
            return;
        }

        self.diagnostics.push(Diagnostic::new(
            format!("expected {text}, found {}", self.peek().repr()),
            &self.filename,
            self.peek().start,
            self.peek().end,
        ));
    }
}

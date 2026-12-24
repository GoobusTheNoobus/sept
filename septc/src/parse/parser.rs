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

    /// makes sure each node gets a unique node id, which allows for
    /// references to that node to use the id, without Rust forcing you to
    /// define limetimes
    pub(super) fn next_id(&mut self) -> usize {
        self.current_node_id += 1;
        self.current_node_id - 1
    }

    /// detects if the cursor is at the end of the list of tokens
    pub(super) fn end(&self) -> bool {
        self.peek().kind == TokenKind::EndOfFile
    }

    /// gets a copy of the current token
    pub(super) fn peek(&self) -> Token {
        if self.pos >= self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos].clone()
    }

    /// gets a copy of the token offset away from the current token
    #[allow(dead_code)]
    pub(super) fn peek_offset(&self, offset: usize) -> Token {
        if self.pos + offset > self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos + offset].clone()
    }

    /// expect a semicolon
    pub(super) fn expect_semicolon(&mut self) {
        match self.expect(TokenKind::Semicolon) {
            Ok(cool_unit_type) => cool_unit_type,
            Err(token) => {
                self.diagnostics.push(Diagnostic::new(
                    format!("expected ';', found {}", token.repr()),
                    &self.filename,
                    token.start,
                    token.end,
                ));
            }
        }
    }

    /// advances by 1 and gets the old token
    pub(super) fn next(&mut self) -> Token {
        self.pos += 1;
        self.tokens[self.pos - 1].clone()
    }

    /// advances by multiple slots
    #[allow(dead_code)]
    pub(super) fn next_multiple(&mut self, offset: usize) {
        self.pos += offset;
    }

    /// expects a token of a certain kind, and consumes it
    /// returns Ok(()) if what we expect is true, otherwise returns Err(token) where token is
    /// the token that wasn't expected
    pub(super) fn expect(&mut self, kind: TokenKind) -> Result<(), Token> {
        if self.peek().kind == kind {
            self.next();
            return Ok(());
        }

        Err(self.peek())
    }
}

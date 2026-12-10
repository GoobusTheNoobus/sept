use crate::{
    ast::{ASTExpression, ASTProgram},
    diagnostic::Diagnostic,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenKind {
    EndOfFile,
    Integer,
    Float,
    Identifier,

    Plus,
    Minus,
    Star,
    Slash,

    LeftParenth,
    RightParenth,
}

#[derive(Debug, Clone)]
pub struct Token {
    text: String,
    start: usize,
    end: usize,

    kind: TokenKind,
}

impl Token {
    pub fn new(text: &str, start: usize, end: usize, kind: TokenKind) -> Self {
        Self {
            text: String::from(text),
            start,
            end,
            kind,
        }
    }

    pub fn repr(&self) -> String {
        if self.kind == TokenKind::EndOfFile {
            "EOF".to_string()
        } else {
            format!("'{}'", self.text)
        }
    }
}

pub struct Lexer {
    text: Vec<char>,
    pos: usize,
    diagnostics: Vec<Diagnostic>,
    tokens: Vec<Token>,

    filename: String,
}

impl Lexer {
    pub fn new(text: &str, filename: &str) -> Self {
        Self {
            text: text.chars().collect(),
            pos: 0,
            diagnostics: Vec::new(),
            tokens: Vec::new(),
            filename: String::from(filename),
        }
    }

    pub fn lex(&mut self) -> Result<Vec<Token>, Vec<Diagnostic>> {
        while !self.end() {
            if self.peek().is_whitespace() {
                self.next();
                continue;
            }

            if self.try_lex_num() {
                continue;
            }

            if self.try_lex_word() {
                continue;
            }

            if self.try_lex_symbol() {
                continue;
            }

            self.diagnostics.push(Diagnostic::new(
                format!("unexpected character '{}'", self.peek()),
                &self.filename,
                self.pos,
                self.pos + 1,
            ));

            self.next();
        }

        if self.diagnostics.len() > 0 {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        self.tokens
            .push(Token::new("", self.pos, self.pos, TokenKind::EndOfFile));
        Ok(std::mem::take(&mut self.tokens))
    }

    // returns true if it successfully lexed a number
    fn try_lex_num(&mut self) -> bool {
        // isn't a number
        if !self.peek().is_numeric() {
            return false;
        }

        let mut text = String::new();
        let start = self.pos;

        let mut dots = 0;
        while !self.end() && (self.peek().is_numeric() || self.peek() == '.') {
            let cur = self.next();
            text.push(cur);

            if cur == '.' {
                dots += 1;
            }
        }

        let end = self.pos;

        if dots > 1 {
            self.diagnostics.push(Diagnostic::new(
                format!("too many dots in string literal"),
                &self.filename,
                start,
                end,
            ));
        }

        self.tokens.push(Token::new(
            &text,
            start,
            end,
            if dots == 0 {
                TokenKind::Integer
            } else {
                TokenKind::Float
            },
        ));

        true
    }

    fn try_lex_symbol(&mut self) -> bool {
        match self.peek() {
            '(' => {
                self.tokens.push(Token::new(
                    "(",
                    self.pos,
                    self.pos + 1,
                    TokenKind::LeftParenth,
                ));
                self.next();
                true
            }

            ')' => {
                self.tokens.push(Token::new(
                    ")",
                    self.pos,
                    self.pos + 1,
                    TokenKind::RightParenth,
                ));
                self.next();
                true
            }

            '+' => {
                self.tokens
                    .push(Token::new("+", self.pos, self.pos + 1, TokenKind::Plus));
                self.next();
                true
            }

            '-' => {
                self.tokens
                    .push(Token::new("-", self.pos, self.pos + 1, TokenKind::Minus));
                self.next();
                true
            }

            '*' => {
                self.tokens
                    .push(Token::new("*", self.pos, self.pos + 1, TokenKind::Star));
                self.next();
                true
            }

            '/' => {
                // double slash = comment
                if self.peek_offset(1) == '/' {
                    self.skip_commment();
                    return true;
                }

                self.tokens
                    .push(Token::new("/", self.pos, self.pos + 1, TokenKind::Slash));
                self.next();
                true
            }

            _ => false,
        }
    }

    fn try_lex_word(&mut self) -> bool {
        // isn't a identifier
        // identifiers can start with a letter or underscore
        if self.peek() != '_' && !self.peek().is_alphabetic() {
            return false;
        }

        let mut text = String::new();
        let start = self.pos;

        // identifier bodies can have a letter, underscore, or a number
        while !self.end() && (self.peek().is_alphanumeric() || self.peek() == '_') {
            text.push(self.next());
        }

        let end = self.pos;
        self.tokens
            .push(Token::new(&text, start, end, TokenKind::Identifier));

        true
    }

    fn skip_commment(&mut self) -> () {
        while !self.end() && self.peek() != '\n' {
            self.next();
        }
    }

    fn end(&self) -> bool {
        self.pos >= self.text.len()
    }

    fn peek(&self) -> char {
        self.text.get(self.pos).copied().unwrap_or('\0')
    }

    fn peek_offset(&self, offset: usize) -> char {
        self.text.get(self.pos + offset).copied().unwrap_or('\0')
    }

    fn next(&mut self) -> char {
        let cur = self.peek();
        self.pos += 1;

        cur
    }

    fn next_multiple(&mut self, offset: usize) -> () {
        self.pos += offset;
    }
}

pub struct Parser {
    source: String,
    tokens: Vec<Token>,
    pos: usize,

    diagnostics: Vec<Diagnostic>,
    filename: String,
}

impl Parser {
    pub fn new(source: &str, filename: &str) -> Self {
        let mut lexer = Lexer::new(source, filename);
        match lexer.lex() {
            Ok(tokens) => {
                return Self {
                    source: source.to_string(),
                    tokens,
                    pos: 0,
                    diagnostics: Vec::new(),
                    filename: String::from(filename),
                };
            }
            Err(diagnostics) => {
                return Self {
                    source: source.to_string(),
                    tokens: Vec::new(),
                    pos: 0,
                    diagnostics,
                    filename: String::from(filename),
                };
            }
        };
    }

    pub fn parse(&mut self) -> Result<ASTProgram, Vec<Diagnostic>> {
        if !self.diagnostics.is_empty() {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        let mut ast = ASTProgram::new(&self.filename, &self.source);

        while !self.end() {
            ast.nodes.push(self.parse_expr());
        }

        if !self.diagnostics.is_empty() {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        Ok(ast)
    }

    fn parse_expr(&mut self) -> ASTExpression {
        // wrapper around the lowest precedence available
        self.parse_add()
    }

    fn parse_add(&mut self) -> ASTExpression {
        let mut lhs = self.parse_multi();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Plus || self.peek().kind == TokenKind::Minus)
        {
            let op = self.next().kind;

            let rhs = self.parse_multi();
            let end = rhs.end;

            lhs = ASTExpression::binary(lhs, rhs, op, start, end);
        }

        lhs
    }

    fn parse_multi(&mut self) -> ASTExpression {
        let mut lhs = self.parse_unary();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Star || self.peek().kind == TokenKind::Slash)
        {
            let op = self.next().kind;

            let rhs = self.parse_unary();
            let end = rhs.end;

            lhs = ASTExpression::binary(lhs, rhs, op, start, end);
        }

        lhs
    }

    fn parse_unary(&mut self) -> ASTExpression {
        if !self.end()
            && (self.peek().kind == TokenKind::Plus || self.peek().kind == TokenKind::Minus)
        {
            let start = self.peek().start;
            let op = self.next().kind;
            let expr = self.parse_unary();
            let end = expr.end;

            ASTExpression::unary(expr, op, start, end)
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> ASTExpression {
        let start = self.peek().start;
        let end = self.peek().end;

        match self.peek().kind {
            TokenKind::Integer => ASTExpression::int(
                match self.next().text.parse::<i32>() {
                    Ok(int) => int,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            format!("invalid integer literal"),
                            &self.filename,
                            start,
                            end,
                        ));
                        0
                    }
                },
                start,
                end,
            ),

            TokenKind::Float => ASTExpression::float(
                match self.next().text.parse::<f64>() {
                    Ok(float) => float,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            format!("invalid float literal"),
                            &self.filename,
                            start,
                            end,
                        ));
                        0.0
                    }
                },
                start,
                end,
            ),

            TokenKind::Identifier => ASTExpression::identifier(&self.next().text, start, end),

            TokenKind::LeftParenth => {
                self.next();

                let expr = self.parse_expr();

                match self.expect(TokenKind::RightParenth) {
                    Ok(_) => {}
                    Err(token) => {
                        let d = Diagnostic::new(
                            format!("expected ')', found {}", &token.repr()),
                            &self.filename,
                            token.start,
                            token.end,
                        );
                        self.diagnostics.push(d);
                    }
                };

                expr
            }

            _ => {
                let text = self.next().repr();

                self.diagnostics.push(Diagnostic::new(
                    format!("expected expression, found {}", text),
                    &self.filename,
                    start,
                    end,
                ));
                ASTExpression::error(start, end)
            }
        }
    }

    fn end(&self) -> bool {
        self.peek().kind == TokenKind::EndOfFile
    }

    fn peek(&self) -> Token {
        if self.pos >= self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos].clone()
    }

    fn peek_offset(&self, offset: usize) -> Token {
        if self.pos + offset > self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos + offset].clone()
    }

    fn next(&mut self) -> Token {
        self.pos += 1;
        self.tokens[self.pos - 1].clone()
    }

    fn next_multiple(&mut self, offset: usize) -> () {
        self.pos += offset;
    }

    fn expect(&mut self, kind: TokenKind) -> Result<(), Token> {
        if self.peek().kind == kind {
            self.next();
            return Ok(());
        }

        Err(self.peek())
    }
}

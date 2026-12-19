use crate::{
    ast::{ASTKind, ASTNode, ASTProgram},
    diagnostic::Diagnostic,
};

/// enum for what kind a token is parsed is
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenKind {
    EndOfFile,
    Integer,
    Float,
    String,
    Boolean,
    Identifier,

    KeywordVar,
    KeywordCon,
    KeywordLog,
    KeywordIf,
    KeywordElse,
    KeywordWhile,

    Plus,
    Minus,
    Star,
    Slash,
    Equal,

    AndAnd,
    OrOr,
    Bang,

    EqualEqual,
    BangEqual,
    LessThan,
    MoreThan,
    LessEqual,
    MoreEqual,

    LeftParenth,
    RightParenth,
    LeftBrace,
    RightBrace,
    Semicolon,
}

impl TokenKind {
    /// gets the operator representation if the token is an operator
    pub fn as_operator_string(&self) -> String {
        match &self {
            Self::AndAnd => "&&".to_string(),
            Self::OrOr => "||".to_string(),
            Self::Bang => "!".to_string(),
            Self::Plus => "+".to_string(),
            Self::Minus => "-".to_string(),
            Self::Star => "*".to_string(),
            Self::Slash => "/".to_string(),
            Self::Equal => "=".to_string(),
            Self::EqualEqual => "==".to_string(),
            Self::BangEqual => "!=".to_string(),
            Self::LessEqual => "<=".to_string(),
            Self::LessThan => "<".to_string(),
            Self::MoreEqual => ">=".to_string(),
            Self::MoreThan => ">".to_string(),
            _ => unreachable!(),
        }
    }
}

/// represents one token, including its location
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

    /// gets the debugging representation for error reporting
    pub fn repr(&self) -> String {
        if self.kind == TokenKind::EndOfFile {
            "EOF".to_string()
        } else if self.kind == TokenKind::String {
            format!("{:?}", self.text)
        } else {
            format!("'{}'", self.text)
        }
    }
}

/// component for tokenizing raw source code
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

            if self.try_lex_string() {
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

        if !self.diagnostics.is_empty() {
            return Err(std::mem::take(&mut self.diagnostics));
        }

        self.tokens
            .push(Token::new("", self.pos, self.pos, TokenKind::EndOfFile));
        Ok(std::mem::take(&mut self.tokens))
    }

    /// tries to lex a number literal - if it is a number, lex and return true, otherwise exit and
    /// return false.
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
                "too many dots in string literal".to_string(),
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

    /// tries to lex a symbol (operator and stuff), and if it is a symbol, lex and returns true, otherwise return
    /// false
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

            '{' => {
                self.tokens.push(Token::new(
                    "{",
                    self.pos,
                    self.pos + 1,
                    TokenKind::LeftBrace,
                ));
                self.next();
                true
            }

            '}' => {
                self.tokens.push(Token::new(
                    "}",
                    self.pos,
                    self.pos + 1,
                    TokenKind::RightBrace,
                ));
                self.next();
                true
            }

            ';' => {
                self.tokens.push(Token::new(
                    ";",
                    self.pos,
                    self.pos + 1,
                    TokenKind::Semicolon,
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

            '&' => {
                if self.peek_offset(1) == '&' {
                    self.tokens
                        .push(Token::new("&&", self.pos, self.pos + 2, TokenKind::AndAnd));
                    self.next_multiple(2);
                    true
                } else {
                    false
                }
            }

            '|' => {
                if self.peek_offset(1) == '|' {
                    self.tokens
                        .push(Token::new("||", self.pos, self.pos + 2, TokenKind::OrOr));
                    self.next_multiple(2);
                    true
                } else {
                    false
                }
            }

            '=' => {
                if self.peek_offset(1) == '=' {
                    self.tokens.push(Token::new(
                        "==",
                        self.pos,
                        self.pos + 2,
                        TokenKind::EqualEqual,
                    ));
                    self.next_multiple(2);
                    true
                } else {
                    self.tokens
                        .push(Token::new("=", self.pos, self.pos + 1, TokenKind::Equal));
                    self.next();
                    true
                }
            }

            '!' => {
                if self.peek_offset(1) == '=' {
                    self.tokens.push(Token::new(
                        "!=",
                        self.pos,
                        self.pos + 2,
                        TokenKind::BangEqual,
                    ));
                    self.next_multiple(2);
                    true
                } else {
                    self.tokens
                        .push(Token::new("!", self.pos, self.pos + 1, TokenKind::Bang));
                    self.next();
                    true
                }
            }

            '>' => {
                if self.peek_offset(1) == '=' {
                    self.tokens.push(Token::new(
                        ">=",
                        self.pos,
                        self.pos + 2,
                        TokenKind::MoreEqual,
                    ));
                    self.next_multiple(2);
                    true
                } else {
                    self.tokens
                        .push(Token::new(">", self.pos, self.pos + 1, TokenKind::MoreThan));
                    self.next();
                    true
                }
            }

            '<' => {
                if self.peek_offset(1) == '=' {
                    self.tokens.push(Token::new(
                        "<=",
                        self.pos,
                        self.pos + 2,
                        TokenKind::LessEqual,
                    ));
                    self.next_multiple(2);
                    true
                } else {
                    self.tokens
                        .push(Token::new("<", self.pos, self.pos + 1, TokenKind::LessThan));
                    self.next();
                    true
                }
            }

            _ => false,
        }
    }

    /// tries to lex a word (identifier or keyword), lex the word and returns true if successful,
    /// returns false if not.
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

        // determine token kind, defaults to Identifier
        let mut kind = TokenKind::Identifier;
        if text == "var" {
            kind = TokenKind::KeywordVar;
        } else if text == "con" {
            kind = TokenKind::KeywordCon;
        } else if text == "log" {
            kind = TokenKind::KeywordLog;
        } else if text == "if" {
            kind = TokenKind::KeywordIf;
        } else if text == "else" {
            kind = TokenKind::KeywordElse;
        } else if text == "while" {
            kind = TokenKind::KeywordWhile;
        } else if text == "true" || text == "false" {
            kind = TokenKind::Boolean;
        }

        self.tokens.push(Token::new(&text, start, end, kind));

        true
    }

    /// tries to lex a string literal, lex the word and returns true if successful,
    /// returns false if not.
    fn try_lex_string(&mut self) -> bool {
        if self.peek() != '"' {
            return false;
        }

        let mut text = String::new();
        let start = self.pos;

        self.next(); // consume opening '"'

        // identifier bodies can have a letter, underscore, or a number
        while !self.end() && self.peek() != '"' && self.peek() != '\n' {
            text.push(match self.peek() {
                '\\' => {
                    self.next();

                    match self.peek() {
                        'n' => '\n',
                        'r' => '\r',
                        '\'' => '\'',
                        '"' => '"',
                        't' => '\t',
                        '\\' => '\\',
                        '\n' => {
                            // unterminated string literal
                            self.diagnostics.push(Diagnostic::new(
                                "unterminated string literal".to_string(),
                                &self.filename,
                                self.pos,
                                self.pos,
                            ));
                            break;
                        }
                        c => {
                            self.diagnostics.push(Diagnostic::new(
                                "unknown escape sequence".to_string(),
                                &self.filename,
                                self.pos,
                                self.pos + 1,
                            ));
                            c
                        }
                    }
                }

                _ => self.peek(),
            });

            self.next();
        }

        if self.peek() == '"' {
            self.next();
        } else {
            self.diagnostics.push(Diagnostic::new(
                "unterminated string literal".to_string(),
                &self.filename,
                self.pos,
                self.pos,
            ));
        }

        let end = self.pos;

        self.tokens
            .push(Token::new(&text, start, end, TokenKind::String));

        true
    }

    /// skips a single line comment //
    fn skip_commment(&mut self) {
        while !self.end() && self.peek() != '\n' {
            self.next();
        }
    }

    /// detects if the cursor is at the end of the text stream
    fn end(&self) -> bool {
        self.pos >= self.text.len()
    }

    /// gets the current character pointed to by the cursor
    fn peek(&self) -> char {
        self.text.get(self.pos).copied().unwrap_or('\0')
    }

    /// gets the character pointed by the cursor moved forward by an offset
    fn peek_offset(&self, offset: usize) -> char {
        self.text.get(self.pos + offset).copied().unwrap_or('\0')
    }

    /// advances and returns the character at the old position
    fn next(&mut self) -> char {
        let cur = self.peek();
        self.pos += 1;

        cur
    }

    /// advances multiple spots
    #[allow(dead_code)]
    fn next_multiple(&mut self, offset: usize) {
        self.pos += offset;
    }
}

/// component that turns a token list into an abstract syntax tree
pub struct Parser {
    source: String,
    tokens: Vec<Token>,
    pos: usize,

    diagnostics: Vec<Diagnostic>,
    filename: String,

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

    /// parses a statement, falls back to parsing expression
    fn parse_statement(&mut self) -> ASTNode {
        match self.peek().kind {
            TokenKind::KeywordWhile => {
                let start = self.pos;

                // consume 'while'
                self.next();

                let expr = self.parse_expr();
                let block = self.parse_statement();

                let end = self.pos;

                ASTNode::while_loop(expr, block, start, end, self.next_id())
            }

            TokenKind::KeywordIf => {
                let start = self.pos;
                // consume 'if'
                self.next();

                let expr = self.parse_expr();
                let block = self.parse_statement();

                let mut else_block: Option<ASTNode> = None;

                // else
                if self.peek().kind == TokenKind::KeywordElse {
                    self.next();
                    else_block = Some(self.parse_statement());
                }

                let end = self.pos;

                ASTNode::conditional(expr, block, else_block, start, end, self.next_id())
            }

            TokenKind::KeywordLog => {
                let start = self.pos;

                // consume 'log'
                self.next();

                let expr = self.parse_expr();
                let end = self.pos;

                self.expect_semicolon();

                ASTNode::log(expr, start, end, self.next_id())
            }

            TokenKind::KeywordVar => {
                let start = self.pos;

                // consume 'var'
                self.next();

                let left = self.parse_expr_no_assignment();

                match &left.kind {
                    ASTKind::Identifier {
                        name: _,
                        symbol_idx: _,
                    } => {}
                    _ => {
                        self.diagnostics.push(Diagnostic::new(
                            "invalid left-hand-side of assignment".to_string(),
                            &self.filename,
                            left.start,
                            left.end,
                        ));
                    }
                }

                if let Err(token) = self.expect(TokenKind::Equal) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected '=', found {}", token.repr()),
                        &self.filename,
                        self.pos,
                        self.pos + 1,
                    ));
                }

                let right = self.parse_expr();
                let end = self.pos;

                self.expect_semicolon();

                ASTNode::var_declaration(left, right, false, start, end, self.next_id())
            }

            TokenKind::KeywordCon => {
                let start = self.pos;

                // consume 'var'
                self.next();

                let left = self.parse_expr_no_assignment();

                match &left.kind {
                    ASTKind::Identifier {
                        name: _,
                        symbol_idx: _,
                    } => {}
                    _ => {
                        self.diagnostics.push(Diagnostic::new(
                            "invalid left-hand-side of assignment".to_string(),
                            &self.filename,
                            left.start,
                            left.end,
                        ));
                    }
                }

                match self.expect(TokenKind::Equal) {
                    Err(token) => {
                        self.diagnostics.push(Diagnostic::new(
                            format!("expected '=', found {}", token.repr()),
                            &self.filename,
                            self.pos,
                            self.pos + 1,
                        ));
                    }
                    Ok(_) => {}
                }

                let right = self.parse_expr();
                let end = self.pos;

                self.expect_semicolon();

                ASTNode::var_declaration(left, right, true, start, end, self.next_id())
            }

            TokenKind::LeftBrace => {
                // we don't know the end yet
                let mut block = ASTNode::block(self.pos, 0, self.next_id());

                self.next();

                while !self.end() && self.peek().kind != TokenKind::RightBrace {
                    let stm = self.parse_statement();

                    match &mut block.kind {
                        ASTKind::Block { nodes } => {
                            nodes.push(stm);
                        }
                        _ => unreachable!(),
                    }
                }

                if let Err(token) = self.expect(TokenKind::RightBrace) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected '}}', found {}", token.repr()),
                        &self.filename,
                        self.peek().start,
                        self.peek().end,
                    ));
                }

                block.end = self.pos;
                block
            }

            _ => {
                let expr = self.parse_expr();
                self.expect_semicolon();
                expr
            }
        }
    }

    /// parses an expression
    fn parse_expr(&mut self) -> ASTNode {
        // wrapper around the lowest precedence available
        // our parser uses the "recursive decent" approach
        self.parse_assignment()
    }

    // parses an expression but skips parse_assignment
    fn parse_expr_no_assignment(&mut self) -> ASTNode {
        self.parse_logical_or()
    }

    /// parses an assignment (like `x = 5`) which btw is an expression
    fn parse_assignment(&mut self) -> ASTNode {
        let lhs = self.parse_expr_no_assignment();

        if !self.end() && self.peek().kind == TokenKind::Equal {
            self.next();

            match lhs.kind {
                ASTKind::Identifier {
                    name: _,
                    symbol_idx: _,
                } => {}
                _ => {
                    self.diagnostics.push(Diagnostic::new(
                        "invalid left-hand-side of assignment".to_string(),
                        &self.filename,
                        lhs.start,
                        lhs.end,
                    ));
                }
            }

            let rhs = self.parse_assignment();
            let start = lhs.start;
            let end = rhs.end;

            ASTNode::var_assignment(lhs, rhs, start, end, self.next_id())
        } else {
            lhs
        }
    }

    /// parses logical or ||
    fn parse_logical_or(&mut self) -> ASTNode {
        let mut lhs = self.parse_logical_and();
        let start = lhs.start;

        while !self.end() && (self.peek().kind == TokenKind::OrOr) {
            let op = self.next().kind;

            let rhs = self.parse_logical_and();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses logical and &&
    fn parse_logical_and(&mut self) -> ASTNode {
        let mut lhs = self.parse_equality();
        let start = lhs.start;

        while !self.end() && (self.peek().kind == TokenKind::AndAnd) {
            let op = self.next().kind;

            let rhs = self.parse_equality();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses equality '==' or '!='
    fn parse_equality(&mut self) -> ASTNode {
        let mut lhs: ASTNode = self.parse_relational();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::EqualEqual
                || self.peek().kind == TokenKind::BangEqual)
        {
            let op = self.next().kind;

            let rhs = self.parse_relational();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses relational comparison operators, like '>' or '>='
    fn parse_relational(&mut self) -> ASTNode {
        let mut lhs: ASTNode = self.parse_add();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::MoreEqual
                || self.peek().kind == TokenKind::MoreThan
                || self.peek().kind == TokenKind::LessEqual
                || self.peek().kind == TokenKind::LessThan)
        {
            let op = self.next().kind;

            let rhs = self.parse_add();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses addition and subtraction
    fn parse_add(&mut self) -> ASTNode {
        let mut lhs = self.parse_multi();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Plus || self.peek().kind == TokenKind::Minus)
        {
            let op = self.next().kind;

            let rhs = self.parse_multi();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses multiplication and division
    fn parse_multi(&mut self) -> ASTNode {
        let mut lhs = self.parse_unary();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Star || self.peek().kind == TokenKind::Slash)
        {
            let op = self.next().kind;

            let rhs = self.parse_unary();
            let end = rhs.end;

            lhs = ASTNode::binary(lhs, rhs, op, start, end, self.next_id());
        }

        lhs
    }

    /// parses unary expressions like positive and negative
    /// for example: -2 is UnaryExpression with - being the operator and 2 being the expression
    fn parse_unary(&mut self) -> ASTNode {
        if !self.end()
            && (self.peek().kind == TokenKind::Plus
                || self.peek().kind == TokenKind::Minus
                || self.peek().kind == TokenKind::Bang)
        {
            let start = self.peek().start;
            let op = self.next().kind;
            let expr = self.parse_unary();
            let end = expr.end;

            ASTNode::unary(expr, op, start, end, self.next_id())
        } else {
            self.parse_primary()
        }
    }

    /// parses a literal value
    fn parse_primary(&mut self) -> ASTNode {
        let start = self.peek().start;
        let end = self.peek().end;

        match self.peek().kind {
            TokenKind::Integer => ASTNode::int(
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
                self.next_id(),
            ),

            TokenKind::Float => ASTNode::float(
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
                self.next_id(),
            ),

            TokenKind::String => ASTNode::string(&self.next().text, start, end, self.next_id()),

            TokenKind::Boolean => ASTNode::boolean(
                match self.next().text.parse::<bool>() {
                    Ok(b) => b,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            format!("invalid boolean literal"),
                            &self.filename,
                            start,
                            end,
                        ));
                        false
                    }
                },
                start,
                end,
                self.next_id(),
            ),

            TokenKind::Identifier => {
                ASTNode::identifier(&self.next().text, start, end, self.next_id())
            }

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
                ASTNode::error(start, end, self.next_id())
            }
        }
    }

    /// expect a semicolon
    fn expect_semicolon(&mut self) -> () {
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

    /// makes sure each node gets a unique node id, which allows for
    /// references to that node to use the id, without Rust forcing you to
    /// define limetimes
    fn next_id(&mut self) -> usize {
        self.current_node_id += 1;
        self.current_node_id - 1
    }

    /// detects if the cursor is at the end of the list of tokens
    fn end(&self) -> bool {
        self.peek().kind == TokenKind::EndOfFile
    }

    /// gets a copy of the current token
    fn peek(&self) -> Token {
        if self.pos >= self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos].clone()
    }

    /// gets a copy of the token offset away from the current token
    #[allow(dead_code)]
    fn peek_offset(&self, offset: usize) -> Token {
        if self.pos + offset > self.tokens.len() - 1 {
            // return end of file
            return self.tokens[self.tokens.len() - 1].clone();
        }

        self.tokens[self.pos + offset].clone()
    }

    /// advances by 1 and gets the old token
    fn next(&mut self) -> Token {
        self.pos += 1;
        self.tokens[self.pos - 1].clone()
    }

    /// advances by multiple slots
    #[allow(dead_code)]
    fn next_multiple(&mut self, offset: usize) -> () {
        self.pos += offset;
    }

    /// expects a token of a certain kind, and consumes it
    /// returns Ok(()) if what we expect is true, otherwise returns Err(token) where token is
    /// the token that wasn't expected
    fn expect(&mut self, kind: TokenKind) -> Result<(), Token> {
        if self.peek().kind == kind {
            self.next();
            return Ok(());
        }

        Err(self.peek())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_ok(src: &str) -> Vec<Token> {
        let mut lexer = Lexer::new(src, "test.lang");
        lexer.lex().unwrap_or_else(|_| {
            panic!("expected lex success, got diagnostics");
        })
    }

    fn lex_err(src: &str) -> Vec<Diagnostic> {
        let mut lexer = Lexer::new(src, "test.lang");
        lexer.lex().unwrap_err()
    }

    fn parse_ok(src: &str) -> ASTProgram {
        let mut parser = Parser::new(src, "test.lang");
        parser.parse().unwrap_or_else(|_| {
            panic!("expected parse success, got diagnostics");
        })
    }

    fn parse_err(src: &str) -> Vec<Diagnostic> {
        let mut parser = Parser::new(src, "test.lang");
        parser.parse().unwrap_err()
    }

    #[test]
    fn lex_empty_input_produces_eof() {
        let tokens = lex_ok("   \n\t  ");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::EndOfFile);
        assert_eq!(tokens[0].repr(), "EOF");
    }

    #[test]
    fn lex_keywords_booleans_and_identifiers() {
        let tokens = lex_ok("var con log if else true false foo _bar1");
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::KeywordVar,
                TokenKind::KeywordCon,
                TokenKind::KeywordLog,
                TokenKind::KeywordIf,
                TokenKind::KeywordElse,
                TokenKind::Boolean,
                TokenKind::Boolean,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::EndOfFile,
            ]
        );
    }

    #[test]
    fn lex_numbers_and_operators() {
        let tokens = lex_ok("42 3.14 + - * / = == ! != < <= > >= && || !");
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Integer,
                TokenKind::Float,
                TokenKind::Plus,
                TokenKind::Minus,
                TokenKind::Star,
                TokenKind::Slash,
                TokenKind::Equal,
                TokenKind::EqualEqual,
                TokenKind::Bang,
                TokenKind::BangEqual,
                TokenKind::LessThan,
                TokenKind::LessEqual,
                TokenKind::MoreThan,
                TokenKind::MoreEqual,
                TokenKind::AndAnd,
                TokenKind::OrOr,
                TokenKind::Bang,
                TokenKind::EndOfFile,
            ]
        );
    }

    #[test]
    fn lex_strings_and_escapes() {
        let tokens = lex_ok(r#""hello\nworld\t\"quote\"\\""#);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::String);
        assert_eq!(tokens[0].text, "hello\nworld\t\"quote\"\\");
        assert_eq!(tokens[0].repr(), r#""hello\nworld\t\"quote\"\\""#);
    }

    #[test]
    fn lex_skips_line_comments() {
        let tokens = lex_ok("var x = 1; // comment with var y = 2;\nlog x;");
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::KeywordVar,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::Integer,
                TokenKind::Semicolon,
                TokenKind::KeywordLog,
                TokenKind::Identifier,
                TokenKind::Semicolon,
                TokenKind::EndOfFile,
            ]
        );
    }

    #[test]
    fn lex_errors_on_unexpected_char_and_unterminated_string() {
        let diags = lex_err("@");
        assert!(!diags.is_empty());

        let str_diags = lex_err(r#""unterminated"#);
        assert!(!str_diags.is_empty());

        let dot_diags = lex_err("1.2.3");
        assert!(!dot_diags.is_empty());
    }

    #[test]
    fn token_operator_strings_match_expected() {
        assert_eq!(TokenKind::AndAnd.as_operator_string(), "&&");
        assert_eq!(TokenKind::OrOr.as_operator_string(), "||");
        assert_eq!(TokenKind::Bang.as_operator_string(), "!");
        assert_eq!(TokenKind::EqualEqual.as_operator_string(), "==");
        assert_eq!(TokenKind::BangEqual.as_operator_string(), "!=");
        assert_eq!(TokenKind::LessEqual.as_operator_string(), "<=");
        assert_eq!(TokenKind::LessThan.as_operator_string(), "<");
        assert_eq!(TokenKind::MoreEqual.as_operator_string(), ">=");
        assert_eq!(TokenKind::MoreThan.as_operator_string(), ">");
    }

    #[test]
    fn parse_declarations_conditionals_and_blocks() {
        let src = r#"
            var a = 10;
            con b = 20;
            if a < b {
                log a + b;
            } else {
                log b;
            }
        "#;
        let program = parse_ok(src);
        assert_eq!(program.nodes.len(), 3);
    }

    #[test]
    fn parse_precedence_and_grouping() {
        let program = parse_ok("(1 + 2) * 3 == 9 && !false || true;");
        assert_eq!(program.nodes.len(), 1);
    }

    #[test]
    fn parse_errors_on_missing_semicolon_and_bad_assignment_lhs() {
        let missing_semi = parse_err("var x = 5");
        assert!(!missing_semi.is_empty());

        let bad_lhs = parse_err("1 = 2;");
        assert!(!bad_lhs.is_empty());

        let bad_var_lhs = parse_err("var 123 = 1;");
        assert!(!bad_var_lhs.is_empty());
    }
}

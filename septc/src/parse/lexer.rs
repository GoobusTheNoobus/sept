use crate::Diagnostic;
use crate::parse::token::{Token, TokenKind};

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

            ',' => {
                self.tokens
                    .push(Token::new(",", self.pos, self.pos + 1, TokenKind::Comma));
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
                if self.peek_offset(1) == '>' {
                    self.tokens
                        .push(Token::new("->", self.pos, self.pos + 2, TokenKind::Arrow));
                    self.next_multiple(2);
                    true
                } else {
                    self.tokens
                        .push(Token::new("-", self.pos, self.pos + 1, TokenKind::Minus));
                    self.next();
                    true
                }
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

            ':' => {
                self.tokens
                    .push(Token::new(":", self.pos, self.pos + 1, TokenKind::Colon));
                self.next();
                true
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
        } else if text == "func" {
            kind = TokenKind::KeywordFunc;
        } else if text == "return" {
            kind = TokenKind::KeywordReturn;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(source: &str) -> Result<Vec<Token>, Vec<Diagnostic>> {
        Lexer::new(source, "test.sept").lex()
    }

    #[test]
    fn lexes_literals_keywords_and_operators() {
        let tokens = lex("var count: int = 42; log count + 1.5;").unwrap();
        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::KeywordVar,
                TokenKind::Identifier,
                TokenKind::Colon,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::Integer,
                TokenKind::Semicolon,
                TokenKind::KeywordLog,
                TokenKind::Identifier,
                TokenKind::Plus,
                TokenKind::Float,
                TokenKind::Semicolon,
                TokenKind::EndOfFile,
            ]
        );
    }

    #[test]
    fn lexes_strings_with_escape_sequences() {
        let tokens = lex(r#"log "hello\nworld \\ \"sept\"";"#).unwrap();
        let string = tokens
            .iter()
            .find(|token| token.kind == TokenKind::String)
            .unwrap();

        assert_eq!(string.text, "hello\nworld \\ \"sept\"");
    }

    #[test]
    fn skips_line_comments_and_whitespace() {
        let tokens = lex("  var // comment\n x = true;").unwrap();

        assert_eq!(tokens[0].kind, TokenKind::KeywordVar);
        assert_eq!(tokens[1].kind, TokenKind::Identifier);
        assert_eq!(tokens[1].text, "x");
        assert_eq!(tokens[2].kind, TokenKind::Equal);
        assert_eq!(tokens[3].kind, TokenKind::Boolean);
    }

    #[test]
    fn reports_too_many_decimal_dots() {
        let diagnostics = lex("1.2.3").unwrap_err();
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_unterminated_string() {
        let diagnostics = lex("\"unterminated").unwrap_err();
        assert!(!diagnostics.is_empty());
    }
}

//! token kinds and token values used by the lexer and parser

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
    KeywordFunc,
    KeywordReturn,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,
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
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Semicolon,
    Colon,
    Comma,
    Arrow,
}

impl TokenKind {
    /// returns the source spelling for operator token kinds.
    pub fn as_operator_string(&self) -> String {
        match &self {
            Self::AndAnd => "&&".to_string(),
            Self::OrOr => "||".to_string(),
            Self::Bang => "!".to_string(),
            Self::Plus => "+".to_string(),
            Self::Minus => "-".to_string(),
            Self::Star => "*".to_string(),
            Self::Slash => "/".to_string(),
            Self::Percent => "%".to_string(),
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
    pub text: String,
    pub start: usize,
    pub end: usize,

    pub kind: TokenKind,
}

impl Token {
    /// creates a token at the given source range.
    pub fn new(text: &str, start: usize, end: usize, kind: TokenKind) -> Self {
        Self {
            text: String::from(text),
            start,
            end,
            kind,
        }
    }

    /// formats a token for diagnostics and debugging.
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

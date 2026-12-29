//! tests for lexical analysis behavior.
//!
//! verifies that the basic functions of the lexer functions correctly

#[cfg(test)]
mod tests {
    use crate::Diagnostic;
    use crate::parse::lexer::Lexer;
    use crate::parse::token::{Token, TokenKind};

    /// lexes source text and returns tokens or diagnostics.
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
    fn lexes_delimiters_and_brackets() {
        let tokens = lex(",()[]{};:->").unwrap();
        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Comma,
                TokenKind::LeftParenth,
                TokenKind::RightParenth,
                TokenKind::LeftBracket,
                TokenKind::RightBracket,
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Semicolon,
                TokenKind::Colon,
                TokenKind::Arrow,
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

    /// Tests unterminated-string diagnostics.
    #[test]
    fn reports_unterminated_string() {
        let diagnostics = lex("\"unterminated").unwrap_err();
        assert!(!diagnostics.is_empty());
    }
}

use crate::Diagnostic;
use crate::ast::{ASTKind, ASTNode};
use crate::parse::parser::Parser;
use crate::parse::token::TokenKind;

impl Parser {
    /// parses a statement, falls back to parsing expression
    pub(super) fn parse_statement(&mut self) -> ASTNode {
        match self.peek().kind {
            TokenKind::KeywordWhile => self.parse_while(),
            TokenKind::KeywordIf => self.parse_if(),
            TokenKind::KeywordLog => self.parse_log(),
            TokenKind::KeywordVar | TokenKind::KeywordCon => self.parse_var_declaration(),
            TokenKind::LeftBrace => self.parse_block(),
            _ => {
                let expr = self.parse_expr();
                self.expect_semicolon();
                expr
            }
        }
    }

    fn parse_while(&mut self) -> ASTNode {
        let start = self.pos;

        // consume 'while'
        self.next();

        let expr = self.parse_expr();
        let block = self.parse_statement();

        let end = self.pos;

        ASTNode::while_loop(expr, block, start, end, self.next_id())
    }

    fn parse_if(&mut self) -> ASTNode {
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

    fn parse_log(&mut self) -> ASTNode {
        let start = self.pos;

        // consume 'log'
        self.next();

        let expr = self.parse_expr();
        let end = self.pos;

        self.expect_semicolon();

        ASTNode::log(expr, start, end, self.next_id())
    }

    fn parse_var_declaration(&mut self) -> ASTNode {
        let start = self.pos;
        let constant = self.peek().kind == TokenKind::KeywordCon;

        // consume 'var' or 'con'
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

        // type annotation
        let mut type_: Option<ASTNode> = None;
        if self.peek().kind == TokenKind::Colon {
            self.next(); // skip :
            type_ = Some(self.parse_typename());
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

        ASTNode::var_declaration(left, type_, right, constant, start, end, self.next_id())
    }

    fn parse_block(&mut self) -> ASTNode {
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
}

//! parsing helpers for sept statements and declarations.

use crate::Diagnostic;
use crate::ast::ASTKind::Identifier;
use crate::ast::{ASTKind, ASTNode};
use crate::parse::parser::Parser;
use crate::parse::token::TokenKind;

impl Parser {
    /// parses a top level declaration (syntax is limited at the top level)
    pub(super) fn parse_top_level(&mut self) -> ASTNode {
        match self.peek().kind {
            TokenKind::KeywordFn => self.parse_fn(),
            TokenKind::KeywordCon => self.parse_var_declaration(),
            _ => {
                let stm = self.parse_statement();
                self.diagnostics.push(Diagnostic::new(
                    "this syntax is not allowed at top level".to_string(),
                    &self.filename,
                    stm.start,
                    stm.end,
                ));
                stm
            }
        }
    }

    /// parses a statement at the current token (must be inside function).
    pub(super) fn parse_statement(&mut self) -> ASTNode {
        match self.peek().kind {
            TokenKind::KeywordWhile => self.parse_while(),
            TokenKind::KeywordIf => self.parse_if(),
            TokenKind::KeywordVar | TokenKind::KeywordCon => self.parse_var_declaration(),
            TokenKind::LeftBrace => self.parse_block(),
            TokenKind::KeywordReturn => self.parse_return(),
            _ => {
                let expr = self.parse_expr();
                self.expect_semicolon();
                expr
            }
        }
    }

    /// parses a function definition.
    fn parse_fn(&mut self) -> ASTNode {
        let start = self.pos;

        // consume 'fn'
        self.next();

        let func = self.parse_primary();

        if let Identifier {
            name: _,
            symbol_idx: _,
        } = func.kind
        {
        } else {
            self.diagnostics.push(Diagnostic::new(
                "invalid function name".to_string(),
                &self.filename,
                func.start,
                func.end,
            ));
        }

        self.expect(TokenKind::LeftParenth, "'('");

        let mut params: Vec<ASTNode> = vec![];

        while !self.end() && self.peek().kind != TokenKind::RightParenth {
            params.push(self.parse_param());

            if self.peek().kind == TokenKind::RightParenth {
                break;
            }

            self.expect(TokenKind::Comma, "','");
        }

        self.expect(TokenKind::RightParenth, "')'");

        let mut return_annotated_ty: Option<ASTNode> = None;
        if self.peek().kind == TokenKind::Arrow {
            self.next();

            return_annotated_ty = Some(self.parse_typename());
        }

        let mut body: Option<ASTNode> = None;
        if self.peek().kind == TokenKind::LeftBrace {
            body = Some(self.parse_block())
        } /*else {
        self.expect_semicolon();
        }*/

        let end = self.pos;

        ASTNode::new(
            ASTKind::func_def(func, params, return_annotated_ty, body),
            start,
            end,
            self.next_id(),
        )
    }

    /// parses a function parameter.
    fn parse_param(&mut self) -> ASTNode {
        let start = self.pos;

        let param = self.parse_primary();

        match param.kind {
            ASTKind::Identifier {
                name: _,
                symbol_idx: _,
            } => {}
            _ => {
                self.diagnostics.push(Diagnostic::new(
                    "invalid parameter, must be identifier".to_string(),
                    &self.filename,
                    param.start,
                    param.end,
                ));
            }
        }

        if self.peek().kind != TokenKind::Colon {
            self.diagnostics.push(Diagnostic::new(
                "parameters must have annotated type".to_string(),
                &self.filename,
                self.peek().start,
                self.peek().end,
            ));

            let end = self.pos;
            ASTNode::new(
                ASTKind::func_param(param, ASTNode::new(ASTKind::Error, 0, 0, 0)),
                start,
                end,
                self.next_id(),
            )
        } else {
            self.next();

            let annotated_type = self.parse_typename();

            let end = self.pos;

            ASTNode::new(
                ASTKind::func_param(param, annotated_type),
                start,
                end,
                self.next_id(),
            )
        }
    }

    /// parses a while-loop statement.
    fn parse_while(&mut self) -> ASTNode {
        let start = self.pos;

        // consume 'while'
        self.next();

        let expr = self.parse_expr();
        let block = self.parse_statement();

        let end = self.pos;

        ASTNode::new(ASTKind::while_loop(expr, block), start, end, self.next_id())
    }

    /// parses a conditional statement.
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

        ASTNode::new(
            ASTKind::conditional(expr, block, else_block),
            start,
            end,
            self.next_id(),
        )
    }

    /// parses a return statement.
    fn parse_return(&mut self) -> ASTNode {
        let start = self.peek().start;

        self.next();

        if self.peek().kind == TokenKind::Semicolon {
            let end = self.peek().end;
            self.next();
            return ASTNode::new(ASTKind::return_stm(None), start, end, self.next_id());
        }

        let expr = self.parse_expr();

        let end = self.peek().end;
        self.expect_semicolon();

        ASTNode::new(ASTKind::return_stm(Some(expr)), start, end, self.next_id())
    }

    /// parses a variable declaration.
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
        let mut ty: Option<ASTNode> = None;
        if self.peek().kind == TokenKind::Colon {
            self.next(); // skip :
            ty = Some(self.parse_typename());
        }

        self.expect(TokenKind::Equal, "'='");

        let right = self.parse_expr();
        let end = self.pos;

        self.expect_semicolon();

        ASTNode::new(
            ASTKind::var_declaration(left, ty, right, constant),
            start,
            end,
            self.next_id(),
        )
    }

    /// parses a block of statements.
    fn parse_block(&mut self) -> ASTNode {
        // we don't know the end yet
        let mut block = ASTNode::new(ASTKind::block(), self.pos, 0, self.next_id());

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

        self.expect(TokenKind::RightBrace, "'}'");

        block.end = self.pos;
        block
    }
}

//! parsing helpers for sept expressions and type names.

use crate::Diagnostic;
use crate::ast::{ASTKind, ASTNode, TypeNameKind};
use crate::parse::parser::Parser;
use crate::parse::token::TokenKind;

impl Parser {
    /// parses an expression, including assignment.
    pub(super) fn parse_expr(&mut self) -> ASTNode {
        // wrapper around the lowest precedence available
        // our parser uses the "recursive decent" approach
        self.parse_assignment()
    }

    /// parses an expression without assignment.
    pub(super) fn parse_expr_no_assignment(&mut self) -> ASTNode {
        self.parse_logical_or()
    }

    /// parses an assignment expression.
    fn parse_assignment(&mut self) -> ASTNode {
        let lhs = self.parse_expr_no_assignment();

        if !self.end() && self.peek().kind == TokenKind::Equal {
            self.next();

            match lhs.kind {
                ASTKind::Identifier { .. } | ASTKind::SubscriptExpression { .. } => {}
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

            ASTNode::new(
                ASTKind::var_assignment(lhs, rhs),
                start,
                end,
                self.next_id(),
            )
        } else {
            lhs
        }
    }

    /// parses logical-or expressions.
    fn parse_logical_or(&mut self) -> ASTNode {
        let mut lhs = self.parse_logical_and();
        let start = lhs.start;

        while !self.end() && (self.peek().kind == TokenKind::OrOr) {
            let op = self.next().kind;

            let rhs = self.parse_logical_and();
            let end = rhs.end;

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses logical-and expressions.
    fn parse_logical_and(&mut self) -> ASTNode {
        let mut lhs = self.parse_equality();
        let start = lhs.start;

        while !self.end() && (self.peek().kind == TokenKind::AndAnd) {
            let op = self.next().kind;

            let rhs = self.parse_equality();
            let end = rhs.end;

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses equality expressions.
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

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses relational expressions.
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

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses additive expressions.
    fn parse_add(&mut self) -> ASTNode {
        let mut lhs = self.parse_multi();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Plus || self.peek().kind == TokenKind::Minus)
        {
            let op = self.next().kind;

            let rhs = self.parse_multi();
            let end = rhs.end;

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses multiplicative expressions.
    fn parse_multi(&mut self) -> ASTNode {
        let mut lhs = self.parse_unary();
        let start = lhs.start;

        while !self.end()
            && (self.peek().kind == TokenKind::Star
                || self.peek().kind == TokenKind::Slash
                || self.peek().kind == TokenKind::Percent)
        {
            let op = self.next().kind;

            let rhs = self.parse_unary();
            let end = rhs.end;

            lhs = ASTNode::new(ASTKind::binary(lhs, rhs, op), start, end, self.next_id());
        }

        lhs
    }

    /// parses unary expressions.
    fn parse_unary(&mut self) -> ASTNode {
        if !self.end()
            && (self.peek().kind == TokenKind::Plus
                || self.peek().kind == TokenKind::Minus
                || self.peek().kind == TokenKind::Bang)
        {
            let start = self.peek().start;
            let op = self.next().kind;
            let expr = self.parse_postfix();
            let end = expr.end;

            ASTNode::new(ASTKind::unary(expr, op), start, end, self.next_id())
        } else {
            self.parse_postfix()
        }
    }

    /// parses postfix expressions.
    fn parse_postfix(&mut self) -> ASTNode {
        let mut expr = self.parse_primary();

        // using a while loop, we allow chaining like  `get_func()()`
        while !self.end()
            && (self.peek().kind == TokenKind::LeftParenth
                || self.peek().kind == TokenKind::LeftBracket)
        {
            let start = expr.start;

            if self.peek().kind == TokenKind::LeftBracket {
                self.next();
                let index = self.parse_expr();
                self.expect(TokenKind::RightBracket, "']'");
                let end = self.peek_previous().map_or(index.end, |token| token.end);
                expr = ASTNode::new(ASTKind::subscript(expr, index), start, end, self.next_id());
                continue;
            }

            self.next();

            let mut params: Vec<ASTNode> = vec![];

            while !self.end() && self.peek().kind != TokenKind::RightParenth {
                params.push(self.parse_expr());

                if self.peek().kind == TokenKind::RightParenth {
                    break;
                }

                self.expect(TokenKind::Comma, "','");
            }

            self.expect(TokenKind::RightParenth, "')'");

            let end = self.pos;

            expr = ASTNode::new(ASTKind::func_call(expr, params), start, end, self.next_id())
        }

        expr
    }

    /// parses primary expressions.
    pub(super) fn parse_primary(&mut self) -> ASTNode {
        let start = self.peek().start;
        let end = self.peek().end;

        match self.peek().kind {
            TokenKind::Integer => ASTNode::new(
                ASTKind::int(match self.next().text.parse::<i32>() {
                    Ok(int) => int,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            "invalid integer literal".to_string(),
                            &self.filename,
                            start,
                            end,
                        ));
                        0
                    }
                }),
                start,
                end,
                self.next_id(),
            ),

            TokenKind::Float => ASTNode::new(
                ASTKind::float(match self.next().text.parse::<f64>() {
                    Ok(float) => float,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            "invalid float literal".to_string(),
                            &self.filename,
                            start,
                            end,
                        ));
                        0.0
                    }
                }),
                start,
                end,
                self.next_id(),
            ),

            TokenKind::String => ASTNode::new(
                ASTKind::string(&self.next().text),
                start,
                end,
                self.next_id(),
            ),

            TokenKind::Boolean => ASTNode::new(
                ASTKind::boolean(match self.next().text.parse::<bool>() {
                    Ok(b) => b,
                    Err(_) => {
                        self.diagnostics.push(Diagnostic::new(
                            "invalid boolean literal".to_string(),
                            &self.filename,
                            start,
                            end,
                        ));
                        false
                    }
                }),
                start,
                end,
                self.next_id(),
            ),

            TokenKind::Identifier => ASTNode::new(
                ASTKind::identifier(&self.next().text),
                start,
                end,
                self.next_id(),
            ),

            TokenKind::LeftParenth => {
                self.next();

                let expr = self.parse_expr();

                self.expect(TokenKind::RightParenth, "')'");

                expr
            }

            TokenKind::LeftBracket => {
                self.next();
                let mut elements = Vec::new();
                while !self.end() && self.peek().kind != TokenKind::RightBracket {
                    elements.push(self.parse_expr());
                    if self.peek().kind == TokenKind::RightBracket {
                        break;
                    }
                    self.expect(TokenKind::Comma, "','");
                }
                self.expect(TokenKind::RightBracket, "']'");
                let end = self.peek_previous().map_or(start, |token| token.end);
                ASTNode::new(ASTKind::array_literal(elements), start, end, self.next_id())
            }

            _ => {
                let text = self.next().repr();

                self.diagnostics.push(Diagnostic::new(
                    format!("expected expression, found {}", text),
                    &self.filename,
                    start,
                    end,
                ));
                ASTNode::new(ASTKind::Error, start, end, self.next_id())
            }
        }
    }

    /// parses an annotated type name.
    pub(super) fn parse_typename(&mut self) -> ASTNode {
        let token = self.peek();
        let start = token.start;

        if token.kind != TokenKind::Identifier {
            self.diagnostics.push(Diagnostic::new(
                format!("expected type name, found {}", token.repr()),
                &self.filename,
                token.start,
                token.end,
            ));

            self.next();
            return ASTNode::new(ASTKind::Error, token.start, token.end, self.next_id());
        }

        self.next();

        let mut ty_kind = TypeNameKind::Normal(token.text.clone());

        while !self.end() && self.peek().kind == TokenKind::LeftBracket {
            self.next();
            let expr = self.parse_expr();
            self.expect(TokenKind::RightBracket, "']'");

            if let TypeNameKind::Array { lens, .. } = &mut ty_kind {
                lens.push(expr);
            } else {
                ty_kind = TypeNameKind::Array {
                    ty: Box::new(ty_kind),
                    lens: vec![expr],
                };
            };
        }

        let end = self.peek_previous().unwrap().end;

        ASTNode::new(ASTKind::type_name(ty_kind), start, end, self.next_id())
    }
}

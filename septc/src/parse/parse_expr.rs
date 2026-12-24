use crate::Diagnostic;
use crate::ast::{ASTKind, ASTNode};
use crate::parse::parser::Parser;
use crate::parse::token::TokenKind;

impl Parser {
    /// parses an expression
    pub(super) fn parse_expr(&mut self) -> ASTNode {
        // wrapper around the lowest precedence available
        // our parser uses the "recursive decent" approach
        self.parse_assignment()
    }

    // parses an expression but skips parse_assignment
    pub(super) fn parse_expr_no_assignment(&mut self) -> ASTNode {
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
            let expr = self.parse_postfix();
            let end = expr.end;

            ASTNode::unary(expr, op, start, end, self.next_id())
        } else {
            self.parse_postfix()
        }
    }

    /// parses a postfix expression, like function calls
    fn parse_postfix(&mut self) -> ASTNode {
        let mut expr = self.parse_primary();

        // using a while loop, we allow chaining like  `get_func()()`
        while !self.end() && self.peek().kind == TokenKind::LeftParenth {
            let start = expr.start;

            // consume '('
            self.next();

            let mut params: Vec<ASTNode> = vec![];

            while !self.end() && self.peek().kind != TokenKind::RightParenth {
                params.push(self.parse_expr());

                if self.peek().kind == TokenKind::RightParenth {
                    break;
                }

                if let Err(token) = self.expect(TokenKind::Comma) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected ',', found {}", token.repr()),
                        &self.filename,
                        self.pos,
                        self.pos + 1,
                    ));
                }
            }

            if let Err(token) = self.expect(TokenKind::RightParenth) {
                self.diagnostics.push(Diagnostic::new(
                    format!("expected ')', found '{}", token.repr()),
                    &self.filename,
                    self.pos,
                    self.pos + 1,
                ));
            }

            let end = self.pos;

            expr = ASTNode::func_call(expr, params, start, end, self.next_id())
        }

        expr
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
                            "invalid integer literal".to_string(),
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
                            "invalid float literal".to_string(),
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
                            "invalid boolean literal".to_string(),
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
                            format!("expected ')', found {}", token.repr()),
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

    pub(super) fn parse_typename(&mut self) -> ASTNode {
        let token = self.peek();

        if token.kind != TokenKind::Identifier {
            self.diagnostics.push(Diagnostic::new(
                format!("expected type name, found {}", token.repr()),
                &self.filename,
                token.start,
                token.end,
            ));

            self.next();
            return ASTNode::error(token.start, token.end, self.next_id());
        }

        self.next();

        ASTNode::identifier(&token.text, token.start, token.end, self.next_id())
    }
}

use crate::ast::{ASTKind, ASTNode, ASTProgram};
use crate::diagnostic::Diagnostic;
use crate::parse::{
    lexer::Lexer,
    token::{Token, TokenKind},
};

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

            TokenKind::KeywordVar | TokenKind::KeywordCon => {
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

    /// expect a semicolon
    fn expect_semicolon(&mut self) {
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

    fn parse_typename(&mut self) -> ASTNode {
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
    fn next_multiple(&mut self, offset: usize) {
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

    fn parse(source: &str) -> Result<ASTProgram, Vec<Diagnostic>> {
        Parser::new(source, "test.sept").parse()
    }

    #[test]
    fn parses_variable_declaration_with_type_annotation() {
        let ast = parse("con answer: int = 42;").unwrap();

        assert_eq!(ast.nodes.len(), 1);
        match &ast.nodes[0].kind {
            ASTKind::VarDeclarationStatement {
                var,
                annotated_type,
                expr,
                constant,
            } => {
                assert_eq!(*constant, true);
                match &var.kind {
                    ASTKind::Identifier { name, .. } => assert_eq!(name, "answer"),
                    kind => panic!("expected identifier, found {kind:?}"),
                }
                match &annotated_type.as_ref().unwrap().kind {
                    ASTKind::Identifier { name, .. } => assert_eq!(name, "int"),
                    kind => panic!("expected type identifier, found {kind:?}"),
                }
                match &expr.kind {
                    ASTKind::Integer { value } => assert_eq!(*value, 42),
                    kind => panic!("expected integer, found {kind:?}"),
                }
            }
            kind => panic!("expected variable declaration, found {kind:?}"),
        }
    }

    #[test]
    fn parses_assignment_expression() {
        let ast = parse("x = y + 2;").unwrap();

        assert_eq!(ast.nodes.len(), 1);
        match &ast.nodes[0].kind {
            ASTKind::VarAssignmentExpression { var, expr } => {
                match &var.kind {
                    ASTKind::Identifier { name, .. } => assert_eq!(name, "x"),
                    kind => panic!("expected identifier, found {kind:?}"),
                }
                assert!(matches!(expr.kind, ASTKind::BinaryExpression { .. }));
            }
            kind => panic!("expected assignment, found {kind:?}"),
        }
    }

    #[test]
    fn parses_expression_precedence() {
        let ast = parse("1 + 2 * 3;").unwrap();

        match &ast.nodes[0].kind {
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                assert_eq!(*op, TokenKind::Plus);
                assert!(matches!(lhs.kind, ASTKind::Integer { value: 1 }));
                assert!(matches!(rhs.kind, ASTKind::BinaryExpression { op: TokenKind::Star, .. }));
            }
            kind => panic!("expected binary expression, found {kind:?}"),
        }
    }

    #[test]
    fn parses_if_else_and_block() {
        let ast = parse("if true { log 1; } else { log 2; }").unwrap();

        match &ast.nodes[0].kind {
            ASTKind::Conditional { condition, if_block, else_block } => {
                assert!(matches!(condition.kind, ASTKind::Boolean { value: true }));
                assert!(matches!(if_block.kind, ASTKind::Block { .. }));
                assert!(matches!(else_block.as_deref().unwrap().kind, ASTKind::Block { .. }));
            }
            kind => panic!("expected conditional, found {kind:?}"),
        }
    }

    #[test]
    fn parses_function_call_parameters() {
        let ast = parse("println(\"hello\", 3);").unwrap();

        match &ast.nodes[0].kind {
            ASTKind::FunctionCall { expr, params } => {
                assert!(matches!(expr.kind, ASTKind::Identifier { .. }));
                assert_eq!(params.len(), 2);
                assert!(matches!(params[0].kind, ASTKind::String { .. }));
                assert!(matches!(params[1].kind, ASTKind::Integer { .. }));
            }
            kind => panic!("expected function call, found {kind:?}"),
        }
    }

    #[test]
    fn reports_missing_semicolon() {
        let diagnostics = parse("var x = 1").unwrap_err();
        assert!(!diagnostics.is_empty());
    }
}

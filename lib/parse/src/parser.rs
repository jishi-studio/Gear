use std::collections::HashSet;
use crate::token::{Token, TokenKind};
use gear_ast::*;
use gear_basic::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    struct_names: HashSet<String>,
    enum_names: HashSet<String>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            pos: 0,
            struct_names: HashSet::new(),
            enum_names: HashSet::new(),
        }
    }

    fn peek(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    fn peek_at(&self, offset: usize) -> &TokenKind {
        if self.pos + offset < self.tokens.len() {
            &self.tokens[self.pos + offset].kind
        } else {
            &TokenKind::Eof
        }
    }

    fn peek_span(&self) -> Span {
        self.tokens[self.pos].span
    }

    fn advance(&mut self) -> &Token {
        let tok = &self.tokens[self.pos];
        self.pos += 1;
        tok
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.peek()) == std::mem::discriminant(kind)
    }

    fn expect(&mut self, kind: &TokenKind, msg: &str) -> Result<(), ParseError> {
        if self.check(kind) {
            self.advance();
            Ok(())
        } else {
            Err(ParseError {
                message: msg.to_string(),
                span: self.peek_span(),
            })
        }
    }

    fn collect_type_names(&mut self) {
        for i in 0..self.tokens.len() {
            if self.tokens[i].kind == TokenKind::Struct {
                if i + 1 < self.tokens.len() {
                    if let TokenKind::Ident(ref name) = self.tokens[i + 1].kind {
                        self.struct_names.insert(name.clone());
                    }
                }
            }
            if self.tokens[i].kind == TokenKind::Enum {
                if i + 1 < self.tokens.len() {
                    if let TokenKind::Ident(ref name) = self.tokens[i + 1].kind {
                        self.enum_names.insert(name.clone());
                    }
                }
            }
        }
    }

    fn parse_program(&mut self) -> Result<Program, ParseError> {
        self.collect_type_names();
        let mut items = Vec::new();
        while !self.check(&TokenKind::Eof) {
            items.push(self.parse_item()?);
        }
        Ok(Program { items })
    }

    fn parse_item(&mut self) -> Result<Item, ParseError> {
        match self.peek() {
            TokenKind::Func => Ok(Item::Func(self.parse_func()?)),
            TokenKind::Struct => Ok(Item::Struct(self.parse_struct()?)),
            TokenKind::Enum => Ok(Item::Enum(self.parse_enum()?)),
            _ => {
                let stmt = self.parse_stmt()?;
                Ok(Item::Stmt(stmt))
            }
        }
    }

    fn parse_struct(&mut self) -> Result<StructDecl, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = self.parse_ident("expected struct name")?;

        self.expect(&TokenKind::LBrace, "expected '{'")?;

        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let field_start = self.peek_span();
            let field_name = self.parse_ident("expected field name")?;
            self.expect(&TokenKind::Colon, "expected ':' after field name")?;
            let ty = self.parse_type()?;
            fields.push(StructField {
                name: field_name,
                ty,
                span: Span::new(field_start.start.offset, self.peek_span().end.offset),
            });
            if self.check(&TokenKind::Comma) {
                self.advance();
            }
        }

        self.expect(&TokenKind::RBrace, "expected '}'")?;

        Ok(StructDecl {
            name,
            fields,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_enum(&mut self) -> Result<EnumDecl, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = self.parse_ident("expected enum name")?;

        let raw_type = if self.check(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(&TokenKind::LBrace, "expected '{'")?;

        let mut cases = Vec::new();
        let mut next_raw: i64 = 0;
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            self.expect(&TokenKind::Case, "expected 'case'")?;
            let case_start = self.peek_span();
            let case_name = self.parse_ident("expected case name")?;

            let mut associated_types = Vec::new();
            if self.check(&TokenKind::LParen) {
                self.advance();
                while !self.check(&TokenKind::RParen) {
                    let ty = self.parse_type()?;
                    associated_types.push(ty);
                    if self.check(&TokenKind::Comma) {
                        self.advance();
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')'")?;
            }

            let raw_value = if self.check(&TokenKind::Equals) {
                self.advance();
                if let TokenKind::IntLiteral(v) = self.peek().clone() {
                    self.advance();
                    next_raw = v + 1;
                    Some(v)
                } else {
                    return Err(ParseError {
                        message: "expected integer raw value".to_string(),
                        span: self.peek_span(),
                    });
                }
            } else if raw_type.is_some() {
                let v = next_raw;
                next_raw += 1;
                Some(v)
            } else {
                None
            };

            cases.push(EnumCase {
                name: case_name,
                associated_types,
                raw_value,
                span: Span::new(case_start.start.offset, self.peek_span().end.offset),
            });

            if self.check(&TokenKind::Comma) {
                self.advance();
            }
        }

        self.expect(&TokenKind::RBrace, "expected '}'")?;

        Ok(EnumDecl {
            name,
            cases,
            raw_type,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_func(&mut self) -> Result<FuncDecl, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = self.parse_ident("expected function name")?;

        self.expect(&TokenKind::LParen, "expected '('")?;

        let mut params = Vec::new();
        if !self.check(&TokenKind::RParen) {
            params.push(self.parse_param()?);
            while self.check(&TokenKind::Comma) {
                self.advance();
                params.push(self.parse_param()?);
            }
        }

        self.expect(&TokenKind::RParen, "expected ')'")?;

        let return_type = if self.check(&TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        let body = self.parse_block()?;

        Ok(FuncDecl {
            name,
            params,
            return_type,
            body,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_param(&mut self) -> Result<Param, ParseError> {
        let start_span = self.peek_span();

        let first = self.parse_ident("expected parameter name")?;

        let (label, name) = if let TokenKind::Ident(second) = self.peek().clone() {
            self.advance();
            (Some(first), second)
        } else {
            (None, first)
        };

        self.expect(&TokenKind::Colon, "expected ':' after parameter name")?;
        let ty = self.parse_type()?;

        Ok(Param {
            label,
            name,
            ty,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_type(&mut self) -> Result<Type, ParseError> {
        let base = match self.peek().clone() {
            TokenKind::Ident(n) if n == "String" => {
                self.advance();
                Type::String
            }
            TokenKind::Ident(n) if n == "Int" => {
                self.advance();
                Type::Int
            }
            TokenKind::Ident(n) if n == "Double" => {
                self.advance();
                Type::Double
            }
            TokenKind::Ident(n) if n == "Float" => {
                self.advance();
                Type::Float
            }
            TokenKind::Ident(n) if n == "Bool" => {
                self.advance();
                Type::Bool
            }
            TokenKind::Ident(n) if n == "Character" => {
                self.advance();
                Type::Character
            }
            TokenKind::Ident(n) if n == "Void" => {
                self.advance();
                Type::Void
            }
            TokenKind::Ident(n) => {
                self.advance();
                Type::Custom(n)
            }
            _ => {
                return Err(ParseError {
                    message: "expected type name".to_string(),
                    span: self.peek_span(),
                });
            }
        };

        if self.check(&TokenKind::Question) {
            self.advance();
            Ok(Type::Optional(Box::new(base)))
        } else {
            Ok(base)
        }
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(&TokenKind::LBrace, "expected '{'")?;
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(&TokenKind::RBrace, "expected '}'")?;
        Ok(Block { stmts })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();

        match self.peek() {
            TokenKind::Return => {
                self.advance();
                let value = self.parse_expr()?;
                Ok(Stmt::Return {
                    value,
                    span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                })
            }
            TokenKind::Let => self.parse_let(),
            TokenKind::Var => self.parse_var(),
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::Repeat => self.parse_repeat_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Break => {
                self.advance();
                Ok(Stmt::Break { span: start_span })
            }
            TokenKind::Continue => {
                self.advance();
                Ok(Stmt::Continue { span: start_span })
            }
            TokenKind::Guard => self.parse_guard(),
            TokenKind::Switch => self.parse_switch(),
            _ => {
                let expr = self.parse_expr()?;
                let (op, has_assign) = match self.peek() {
                    TokenKind::Equals => (AssignOp::Assign, true),
                    TokenKind::PlusEq => (AssignOp::AddAssign, true),
                    TokenKind::MinusEq => (AssignOp::SubAssign, true),
                    TokenKind::StarEq => (AssignOp::MulAssign, true),
                    TokenKind::SlashEq => (AssignOp::DivAssign, true),
                    TokenKind::PercentEq => (AssignOp::ModAssign, true),
                    _ => (AssignOp::Assign, false),
                };
                if has_assign {
                    self.advance();
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign {
                        target: expr,
                        op,
                        value,
                        span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                    })
                } else {
                    Ok(Stmt::Expr {
                        expr,
                        span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                    })
                }
            }
        }
    }

    fn parse_let(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = self.parse_ident("expected variable name after 'let'")?;

        let ty = if self.check(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(&TokenKind::Equals, "expected '=' in let declaration")?;
        let value = self.parse_expr()?;

        Ok(Stmt::Let {
            name,
            ty,
            value,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_var(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = self.parse_ident("expected variable name after 'var'")?;

        let ty = if self.check(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(&TokenKind::Equals, "expected '=' in var declaration")?;
        let value = self.parse_expr()?;

        Ok(Stmt::Var {
            name,
            ty,
            value,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_if(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let cond = self.parse_expr()?;
        let then_block = self.parse_block()?;

        let else_block = if self.check(&TokenKind::Else) {
            self.advance();
            if self.check(&TokenKind::If) {
                let nested_if = self.parse_if()?;
                Some(Block { stmts: vec![nested_if] })
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };

        Ok(Stmt::If {
            cond,
            then_block,
            else_block,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let cond = self.parse_expr()?;
        let body = self.parse_block()?;

        Ok(Stmt::While {
            cond,
            body,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_repeat_while(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let body = self.parse_block()?;
        self.expect(&TokenKind::While, "expected 'while' after repeat block")?;
        let cond = self.parse_expr()?;

        Ok(Stmt::RepeatWhile {
            body,
            cond,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_for(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let var = self.parse_ident("expected variable name after 'for'")?;

        self.expect(&TokenKind::In, "expected 'in' in for loop")?;
        let range = self.parse_expr()?;
        let body = self.parse_block()?;

        Ok(Stmt::For {
            var,
            range,
            body,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_guard(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let cond = self.parse_expr()?;
        self.expect(&TokenKind::Else, "expected 'else' after guard condition")?;
        let else_block = self.parse_block()?;

        Ok(Stmt::Guard {
            cond,
            else_block,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_switch(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let subject = self.parse_expr()?;
        self.expect(&TokenKind::LBrace, "expected '{'")?;

        let mut cases = Vec::new();
        let mut default = None;

        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.check(&TokenKind::Default) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after 'default'")?;
                default = Some(self.parse_switch_body()?.0);
            } else if self.check(&TokenKind::Case) {
                self.advance();
                let mut patterns = Vec::new();
                patterns.push(self.parse_switch_pattern()?);
                while self.check(&TokenKind::Comma) {
                    self.advance();
                    patterns.push(self.parse_switch_pattern()?);
                }
                self.expect(&TokenKind::Colon, "expected ':' after case pattern")?;
                let (body, fallthrough) = self.parse_switch_body()?;
                cases.push(SwitchCase { patterns, body, fallthrough });
            } else {
                return Err(ParseError {
                    message: "expected 'case' or 'default' in switch".to_string(),
                    span: self.peek_span(),
                });
            }
        }

        self.expect(&TokenKind::RBrace, "expected '}'")?;

        Ok(Stmt::Switch {
            subject,
            cases,
            default,
            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
        })
    }

    fn parse_switch_pattern(&mut self) -> Result<SwitchPattern, ParseError> {
        if let TokenKind::Ident(_) = self.peek() {
            if let TokenKind::Ident(n) = self.peek().clone() {
                if n == "_" {
                    self.advance();
                    return Ok(SwitchPattern::Wildcard);
                }
            }
        }

        if self.check(&TokenKind::Dot) {
            self.advance();
            let case_name = self.parse_ident("expected case name after '.'")?;
            let mut bindings = Vec::new();
            if self.check(&TokenKind::LParen) {
                self.advance();
                while !self.check(&TokenKind::RParen) {
                    if self.check(&TokenKind::Let) || self.check(&TokenKind::Var) {
                        self.advance();
                    }
                    let bind_name = self.parse_ident("expected binding name")?;
                    bindings.push(bind_name);
                    if self.check(&TokenKind::Comma) {
                        self.advance();
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')'")?;
            }
            return Ok(SwitchPattern::EnumCase {
                enum_name: None,
                case_name,
                bindings,
            });
        }

        if self.check(&TokenKind::Let) || self.check(&TokenKind::Var) {
            self.advance();
            let name = self.parse_ident("expected binding name")?;
            return Ok(SwitchPattern::Bind(name));
        }

        let expr = self.parse_additive()?;
        if self.check(&TokenKind::RangeClosed) || self.check(&TokenKind::RangeHalf) {
            let inclusive = self.check(&TokenKind::RangeClosed);
            self.advance();
            let end = self.parse_additive()?;
            Ok(SwitchPattern::Range(expr, end, inclusive))
        } else {
            Ok(SwitchPattern::Value(expr))
        }
    }

    fn parse_switch_body(&mut self) -> Result<(Block, bool), ParseError> {
        let mut stmts = Vec::new();
        let mut fallthrough = false;
        while !self.check(&TokenKind::Case) && !self.check(&TokenKind::Default) && !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.check(&TokenKind::Fallthrough) {
                self.advance();
                fallthrough = true;
                break;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok((Block { stmts }, fallthrough))
    }

    fn parse_ident(&mut self, msg: &str) -> Result<String, ParseError> {
        match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                Ok(n)
            }
            _ => Err(ParseError {
                message: msg.to_string(),
                span: self.peek_span(),
            }),
        }
    }

    // Expression precedence (low → high):
    // logical_or → logical_and → comparison → range → additive → multiplicative → unary → postfix → primary

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_logical_or()
    }

    fn parse_logical_or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_logical_and()?;
        while self.check(&TokenKind::OrOr) {
            let op_span = self.peek_span();
            self.advance();
            let right = self.parse_logical_and()?;
            left = Expr::Binary {
                op: BinaryOp::Or,
                left: Box::new(left),
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_comparison()?;
        while self.check(&TokenKind::AndAnd) {
            let op_span = self.peek_span();
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_range()?;
        loop {
            let op = match self.peek() {
                TokenKind::EqEq => BinaryOp::Eq,
                TokenKind::NotEq => BinaryOp::Ne,
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::LeEq => BinaryOp::Le,
                TokenKind::GeEq => BinaryOp::Ge,
                _ => break,
            };
            let op_span = self.peek_span();
            self.advance();
            let right = self.parse_range()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }

    fn parse_range(&mut self) -> Result<Expr, ParseError> {
        let left = self.parse_additive()?;
        let inclusive = match self.peek() {
            TokenKind::RangeClosed => true,
            TokenKind::RangeHalf => false,
            _ => return Ok(left),
        };
        let op_span = self.peek_span();
        self.advance();
        let right = self.parse_additive()?;
        Ok(Expr::Range {
            start: Box::new(left),
            end: Box::new(right),
            inclusive,
            span: op_span,
        })
    }

    fn parse_additive(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek() {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            let op_span = self.peek_span();
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                _ => break,
            };
            let op_span = self.peek_span();
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        let start_span = self.peek_span();
        match self.peek() {
            TokenKind::Bang => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                    span: start_span,
                })
            }
            TokenKind::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    operand: Box::new(operand),
                    span: start_span,
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek() {
                TokenKind::Dot => {
                    let dot_span = self.peek_span();
                    self.advance();

                    if let TokenKind::IntLiteral(idx) = self.peek().clone() {
                        self.advance();
                        expr = Expr::TupleIndex {
                            object: Box::new(expr),
                            index: idx as usize,
                            span: dot_span,
                        };
                        continue;
                    }

                    let field = self.parse_ident("expected field name after '.'")?;

                    if let Expr::Ident { name, .. } = &expr {
                        if self.enum_names.contains(name) {
                            let mut associated = Vec::new();
                            if self.check(&TokenKind::LParen) {
                                self.advance();
                                while !self.check(&TokenKind::RParen) {
                                    associated.push(self.parse_expr()?);
                                    if self.check(&TokenKind::Comma) {
                                        self.advance();
                                    }
                                }
                                self.expect(&TokenKind::RParen, "expected ')'")?;
                            }
                            expr = Expr::EnumCase {
                                enum_name: Some(name.clone()),
                                case_name: field,
                                associated,
                                span: dot_span,
                            };
                            continue;
                        }
                    }

                    expr = Expr::MemberAccess {
                        object: Box::new(expr),
                        field,
                        span: dot_span,
                    };
                }
                TokenKind::Bang => {
                    let bang_span = self.peek_span();
                    self.advance();
                    expr = Expr::ForceUnwrap {
                        operand: Box::new(expr),
                        span: bang_span,
                    };
                }
                TokenKind::LBracket => {
                    let bracket_span = self.peek_span();
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(&TokenKind::RBracket, "expected ']'")?;
                    expr = Expr::Subscript {
                        object: Box::new(expr),
                        index: Box::new(index),
                        span: bracket_span,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let start_span = self.peek_span();
        match self.peek().clone() {
            TokenKind::IntLiteral(n) => {
                self.advance();
                Ok(Expr::Int { value: n, span: start_span })
            }
            TokenKind::FloatLiteral(n) => {
                self.advance();
                Ok(Expr::Float { value: n, span: start_span })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool { value: true, span: start_span })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool { value: false, span: start_span })
            }
            TokenKind::Nil => {
                self.advance();
                Ok(Expr::Nil { span: start_span })
            }
            TokenKind::StringLiteral(s) => {
                self.advance();
                if s.contains("\\(") {
                    self.parse_string_interpolation(s, start_span)
                } else {
                    Ok(Expr::String { value: s, span: start_span })
                }
            }
            TokenKind::LParen => {
                self.advance();
                let first = self.parse_expr()?;
                if self.check(&TokenKind::Comma) {
                    let mut elements = vec![first];
                    while self.check(&TokenKind::Comma) {
                        self.advance();
                        elements.push(self.parse_expr()?);
                    }
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                    Ok(Expr::Tuple {
                        elements,
                        span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                    })
                } else {
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                    Ok(first)
                }
            }
            TokenKind::LBracket => {
                self.advance();
                if self.check(&TokenKind::RBracket) {
                    self.advance();
                    Ok(Expr::ArrayLiteral {
                        elements: Vec::new(),
                        span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                    })
                } else {
                    let first_key = self.parse_expr()?;
                    if self.check(&TokenKind::Colon) {
                        self.advance();
                        let first_val = self.parse_expr()?;
                        let mut entries = vec![(first_key, first_val)];
                        while self.check(&TokenKind::Comma) {
                            self.advance();
                            let key = self.parse_expr()?;
                            self.expect(&TokenKind::Colon, "expected ':' in dictionary")?;
                            let val = self.parse_expr()?;
                            entries.push((key, val));
                        }
                        self.expect(&TokenKind::RBracket, "expected ']'")?;
                        Ok(Expr::DictLiteral {
                            entries,
                            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                        })
                    } else {
                        let mut elements = vec![first_key];
                        while self.check(&TokenKind::Comma) {
                            self.advance();
                            elements.push(self.parse_expr()?);
                        }
                        self.expect(&TokenKind::RBracket, "expected ']'")?;
                        Ok(Expr::ArrayLiteral {
                            elements,
                            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                        })
                    }
                }
            }
            TokenKind::Dot => {
                self.advance();
                let case_name = self.parse_ident("expected case name after '.'")?;
                let mut associated = Vec::new();
                if self.check(&TokenKind::LParen) {
                    self.advance();
                    while !self.check(&TokenKind::RParen) {
                        associated.push(self.parse_expr()?);
                        if self.check(&TokenKind::Comma) {
                            self.advance();
                        }
                    }
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                }
                Ok(Expr::EnumCase {
                    enum_name: None,
                    case_name,
                    associated,
                    span: start_span,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if self.check(&TokenKind::LParen) {
                    if self.struct_names.contains(&name) {
                        self.advance();
                        let mut fields = Vec::new();
                        if !self.check(&TokenKind::RParen) {
                            fields.push(self.parse_struct_init_field()?);
                            while self.check(&TokenKind::Comma) {
                                self.advance();
                                fields.push(self.parse_struct_init_field()?);
                            }
                        }
                        self.expect(&TokenKind::RParen, "expected ')'")?;
                        Ok(Expr::StructInit {
                            name,
                            fields,
                            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                        })
                    } else {
                        self.advance();
                        let mut args = Vec::new();
                        if !self.check(&TokenKind::RParen) {
                            args.push(self.parse_expr()?);
                            while self.check(&TokenKind::Comma) {
                                self.advance();
                                args.push(self.parse_expr()?);
                            }
                        }
                        self.expect(&TokenKind::RParen, "expected ')'")?;
                        Ok(Expr::Call {
                            callee: Box::new(Expr::Ident { name, span: start_span }),
                            args,
                            span: Span::new(start_span.start.offset, self.peek_span().end.offset),
                        })
                    }
                } else {
                    Ok(Expr::Ident { name, span: start_span })
                }
            }
            _ => Err(ParseError {
                message: "expected expression".to_string(),
                span: self.peek_span(),
            }),
        }
    }

    fn parse_string_interpolation(&self, s: String, span: Span) -> Result<Expr, ParseError> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '\\' && chars[i + 1] == '(' {
                if !current.is_empty() {
                    parts.push(InterpPart::Str(current.clone()));
                    current.clear();
                }
                i += 2;
                let mut depth = 1;
                let mut expr_str = String::new();
                while i < chars.len() && depth > 0 {
                    if chars[i] == '(' {
                        depth += 1;
                    } else if chars[i] == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    expr_str.push(chars[i]);
                    i += 1;
                }
                i += 1;
                let tokens = crate::lexer::lex(&expr_str).map_err(|e| ParseError {
                    message: format!("error in string interpolation: {}", e.message),
                    span: e.span,
                })?;
                let mut sub_parser = Parser::new(tokens);
                let expr = sub_parser.parse_expr()?;
                parts.push(InterpPart::Expr(expr));
            } else {
                current.push(chars[i]);
                i += 1;
            }
        }
        if !current.is_empty() {
            parts.push(InterpPart::Str(current));
        }
        Ok(Expr::StringInterp { parts, span })
    }

    fn parse_struct_init_field(&mut self) -> Result<(String, Expr), ParseError> {
        let field_name = self.parse_ident("expected field name in struct initializer")?;
        self.expect(&TokenKind::Colon, "expected ':' after field name")?;
        let value = self.parse_expr()?;
        Ok((field_name, value))
    }
}

pub fn parse(tokens: &[Token]) -> Result<Program, ParseError> {
    let mut parser = Parser::new(tokens.to_vec());
    parser.parse_program()
}

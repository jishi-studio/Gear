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
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            pos: 0,
            struct_names: HashSet::new(),
        }
    }

    fn peek(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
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

    fn collect_struct_names(&mut self) {
        for i in 0..self.tokens.len() {
            if self.tokens[i].kind == TokenKind::Struct {
                if i + 1 < self.tokens.len() {
                    if let TokenKind::Ident(ref name) = self.tokens[i + 1].kind {
                        self.struct_names.insert(name.clone());
                    }
                }
            }
        }
    }

    fn parse_program(&mut self) -> Result<Program, ParseError> {
        self.collect_struct_names();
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
            _ => {
                let stmt = self.parse_stmt()?;
                Ok(Item::Stmt(stmt))
            }
        }
    }

    fn parse_struct(&mut self) -> Result<StructDecl, ParseError> {
        let start_span = self.peek_span();
        self.advance(); // struct

        let name = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected struct name".to_string(),
                    span: self.peek_span(),
                });
            }
        };

        self.expect(&TokenKind::LBrace, "expected '{'")?;

        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let field_start = self.peek_span();
            let field_name = match self.peek().clone() {
                TokenKind::Ident(n) => {
                    self.advance();
                    n
                }
                _ => {
                    return Err(ParseError {
                        message: "expected field name".to_string(),
                        span: self.peek_span(),
                    });
                }
            };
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

    fn parse_func(&mut self) -> Result<FuncDecl, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let name = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected function name".to_string(),
                    span: self.peek_span(),
                });
            }
        };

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

        let first = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected parameter name".to_string(),
                    span: self.peek_span(),
                });
            }
        };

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
        match self.peek().clone() {
            TokenKind::Ident(n) if n == "String" => {
                self.advance();
                Ok(Type::String)
            }
            TokenKind::Ident(n) if n == "Int" => {
                self.advance();
                Ok(Type::Int)
            }
            TokenKind::Ident(n) if n == "Bool" => {
                self.advance();
                Ok(Type::Bool)
            }
            TokenKind::Ident(n) if n == "Void" => {
                self.advance();
                Ok(Type::Void)
            }
            TokenKind::Ident(n) => {
                self.advance();
                Ok(Type::Custom(n))
            }
            _ => Err(ParseError {
                message: "expected type name".to_string(),
                span: self.peek_span(),
            }),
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
            _ => {
                let expr = self.parse_expr()?;
                let (op, has_assign) = match self.peek() {
                    TokenKind::Equals => (AssignOp::Assign, true),
                    TokenKind::PlusEq => (AssignOp::AddAssign, true),
                    TokenKind::MinusEq => (AssignOp::SubAssign, true),
                    TokenKind::StarEq => (AssignOp::MulAssign, true),
                    TokenKind::SlashEq => (AssignOp::DivAssign, true),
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

        let name = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected variable name after 'let'".to_string(),
                    span: self.peek_span(),
                });
            }
        };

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

        let name = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected variable name after 'var'".to_string(),
                    span: self.peek_span(),
                });
            }
        };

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

    fn parse_for(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.peek_span();
        self.advance();

        let var = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected variable name after 'for'".to_string(),
                    span: self.peek_span(),
                });
            }
        };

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
        while self.check(&TokenKind::Dot) {
            let dot_span = self.peek_span();
            self.advance();
            let field = match self.peek().clone() {
                TokenKind::Ident(n) => {
                    self.advance();
                    n
                }
                _ => {
                    return Err(ParseError {
                        message: "expected field name after '.'".to_string(),
                        span: self.peek_span(),
                    });
                }
            };
            expr = Expr::MemberAccess {
                object: Box::new(expr),
                field,
                span: dot_span,
            };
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
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool { value: true, span: start_span })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool { value: false, span: start_span })
            }
            TokenKind::StringLiteral(s) => {
                self.advance();
                Ok(Expr::String { value: s, span: start_span })
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "expected ')'")?;
                Ok(expr)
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

    fn parse_struct_init_field(&mut self) -> Result<(String, Expr), ParseError> {
        let field_name = match self.peek().clone() {
            TokenKind::Ident(n) => {
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "expected field name in struct initializer".to_string(),
                    span: self.peek_span(),
                });
            }
        };
        self.expect(&TokenKind::Colon, "expected ':' after field name")?;
        let value = self.parse_expr()?;
        Ok((field_name, value))
    }
}

pub fn parse(tokens: &[Token]) -> Result<Program, ParseError> {
    let mut parser = Parser::new(tokens.to_vec());
    parser.parse_program()
}

use crate::token::{Token, TokenKind};
use gear_basic::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

pub fn lex(src: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut pos = 0;

    while pos < chars.len() {
        let c = chars[pos];

        if c.is_whitespace() {
            pos += 1;
            continue;
        }

        let start = pos;

        match c {
            '(' => {
                tokens.push(Token { kind: TokenKind::LParen, span: Span::new(start, start + 1) });
                pos += 1;
            }
            ')' => {
                tokens.push(Token { kind: TokenKind::RParen, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '{' => {
                tokens.push(Token { kind: TokenKind::LBrace, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '}' => {
                tokens.push(Token { kind: TokenKind::RBrace, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '[' => {
                tokens.push(Token { kind: TokenKind::LBracket, span: Span::new(start, start + 1) });
                pos += 1;
            }
            ']' => {
                tokens.push(Token { kind: TokenKind::RBracket, span: Span::new(start, start + 1) });
                pos += 1;
            }
            ',' => {
                tokens.push(Token { kind: TokenKind::Comma, span: Span::new(start, start + 1) });
                pos += 1;
            }
            ':' => {
                tokens.push(Token { kind: TokenKind::Colon, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '?' => {
                tokens.push(Token { kind: TokenKind::Question, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '+' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::PlusEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '+' => {
                tokens.push(Token { kind: TokenKind::Plus, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '-' if pos + 1 < chars.len() && chars[pos + 1] == '>' => {
                tokens.push(Token { kind: TokenKind::Arrow, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '-' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::MinusEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '-' => {
                tokens.push(Token { kind: TokenKind::Minus, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '*' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::StarEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '*' => {
                tokens.push(Token { kind: TokenKind::Star, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '/' if pos + 1 < chars.len() && chars[pos + 1] == '/' => {
                pos += 2;
                while pos < chars.len() && chars[pos] != '\n' {
                    pos += 1;
                }
            }
            '/' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::SlashEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '/' => {
                tokens.push(Token { kind: TokenKind::Slash, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '%' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::PercentEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '%' => {
                tokens.push(Token { kind: TokenKind::Percent, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '=' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::EqEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '=' => {
                tokens.push(Token { kind: TokenKind::Equals, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '!' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::NotEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '!' => {
                tokens.push(Token { kind: TokenKind::Bang, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '<' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::LeEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '<' => {
                tokens.push(Token { kind: TokenKind::Lt, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '>' if pos + 1 < chars.len() && chars[pos + 1] == '=' => {
                tokens.push(Token { kind: TokenKind::GeEq, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '>' => {
                tokens.push(Token { kind: TokenKind::Gt, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '&' if pos + 1 < chars.len() && chars[pos + 1] == '&' => {
                tokens.push(Token { kind: TokenKind::AndAnd, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '|' if pos + 1 < chars.len() && chars[pos + 1] == '|' => {
                tokens.push(Token { kind: TokenKind::OrOr, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '.' if pos + 2 < chars.len() && chars[pos + 1] == '.' && chars[pos + 2] == '.' => {
                tokens.push(Token { kind: TokenKind::RangeClosed, span: Span::new(start, start + 3) });
                pos += 3;
            }
            '.' if pos + 2 < chars.len() && chars[pos + 1] == '.' && chars[pos + 2] == '<' => {
                tokens.push(Token { kind: TokenKind::RangeHalf, span: Span::new(start, start + 3) });
                pos += 3;
            }
            '.' if pos + 1 < chars.len() && chars[pos + 1] == '.' => {
                tokens.push(Token { kind: TokenKind::RangeClosed, span: Span::new(start, start + 2) });
                pos += 2;
            }
            '.' => {
                tokens.push(Token { kind: TokenKind::Dot, span: Span::new(start, start + 1) });
                pos += 1;
            }
            '"' => {
                pos += 1;
                let mut value = String::new();
                while pos < chars.len() && chars[pos] != '"' {
                    if chars[pos] == '\\' && pos + 1 < chars.len() {
                        if chars[pos + 1] == '(' {
                            value.push('\\');
                            value.push('(');
                            pos += 2;
                            continue;
                        }
                        match chars[pos + 1] {
                            'n' => value.push('\n'),
                            't' => value.push('\t'),
                            '"' => value.push('"'),
                            '\\' => value.push('\\'),
                            other => value.push(other),
                        }
                        pos += 2;
                    } else {
                        value.push(chars[pos]);
                        pos += 1;
                    }
                }
                if pos >= chars.len() {
                    return Err(LexError {
                        message: "unterminated string literal".to_string(),
                        span: Span::new(start, pos),
                    });
                }
                pos += 1;
                tokens.push(Token {
                    kind: TokenKind::StringLiteral(value),
                    span: Span::new(start, pos),
                });
            }
            _ if c.is_ascii_digit() => {
                let mut num = String::new();
                while pos < chars.len() && chars[pos].is_ascii_digit() {
                    num.push(chars[pos]);
                    pos += 1;
                }
                if pos < chars.len() && chars[pos] == '.' && pos + 1 < chars.len() && chars[pos + 1].is_ascii_digit() {
                    num.push('.');
                    pos += 1;
                    while pos < chars.len() && chars[pos].is_ascii_digit() {
                        num.push(chars[pos]);
                        pos += 1;
                    }
                    let value: f64 = num.parse().unwrap();
                    tokens.push(Token {
                        kind: TokenKind::FloatLiteral(value),
                        span: Span::new(start, pos),
                    });
                } else {
                    let value: i64 = num.parse().unwrap();
                    tokens.push(Token {
                        kind: TokenKind::IntLiteral(value),
                        span: Span::new(start, pos),
                    });
                }
            }
            _ if c.is_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                    ident.push(chars[pos]);
                    pos += 1;
                }
                let kind = match ident.as_str() {
                    "func" => TokenKind::Func,
                    "return" => TokenKind::Return,
                    "let" => TokenKind::Let,
                    "var" => TokenKind::Var,
                    "if" => TokenKind::If,
                    "else" => TokenKind::Else,
                    "while" => TokenKind::While,
                    "for" => TokenKind::For,
                    "in" => TokenKind::In,
                    "break" => TokenKind::Break,
                    "continue" => TokenKind::Continue,
                    "guard" => TokenKind::Guard,
                    "true" => TokenKind::True,
                    "false" => TokenKind::False,
                    "struct" => TokenKind::Struct,
                    "enum" => TokenKind::Enum,
                    "switch" => TokenKind::Switch,
                    "case" => TokenKind::Case,
                    "default" => TokenKind::Default,
                    "fallthrough" => TokenKind::Fallthrough,
                    "repeat" => TokenKind::Repeat,
                    "nil" => TokenKind::Nil,
                    _ => TokenKind::Ident(ident),
                };
                tokens.push(Token { kind, span: Span::new(start, pos) });
            }
            _ => {
                return Err(LexError {
                    message: format!("unexpected character '{}'", c),
                    span: Span::new(start, start + 1),
                });
            }
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(pos, pos),
    });

    Ok(tokens)
}

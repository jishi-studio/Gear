use gear_basic::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Func,
    Return,
    Let,
    Var,
    If,
    Else,
    While,
    For,
    In,
    Break,
    Continue,
    Guard,
    True,
    False,
    Struct,

    // Literals
    Ident(String),
    StringLiteral(String),
    IntLiteral(i64),

    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Arrow,
    Equals,
    Dot,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,

    // Comparison operators
    EqEq,
    NotEq,
    Lt,
    Gt,
    LeEq,
    GeEq,

    // Logical operators
    AndAnd,
    OrOr,
    Bang,

    // Range operators
    RangeClosed,  // ...
    RangeHalf,    // ..<

    // Compound assignment operators
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

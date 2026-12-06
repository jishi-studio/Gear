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
    Enum,
    Switch,
    Case,
    Default,
    Fallthrough,
    Repeat,
    Nil,

    // Literals
    Ident(String),
    StringLiteral(String),
    IntLiteral(i64),
    FloatLiteral(f64),

    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Arrow,
    Equals,
    Dot,
    Question,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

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
    PercentEq,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

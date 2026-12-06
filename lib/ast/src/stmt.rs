use crate::expr::Expr;
use crate::ty::Type;
use gear_basic::Span;

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let {
        name: String,
        ty: Option<Type>,
        value: Expr,
        span: Span,
    },
    Var {
        name: String,
        ty: Option<Type>,
        value: Expr,
        span: Span,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    Return {
        value: Expr,
        span: Span,
    },
    If {
        cond: Expr,
        then_block: Block,
        else_block: Option<Block>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Block,
        span: Span,
    },
    RepeatWhile {
        body: Block,
        cond: Expr,
        span: Span,
    },
    For {
        var: String,
        range: Expr,
        body: Block,
        span: Span,
    },
    Break {
        span: Span,
    },
    Continue {
        span: Span,
    },
    Guard {
        cond: Expr,
        else_block: Block,
        span: Span,
    },
    Switch {
        subject: Expr,
        cases: Vec<SwitchCase>,
        default: Option<Block>,
        span: Span,
    },
    Expr {
        expr: Expr,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub struct SwitchCase {
    pub patterns: Vec<SwitchPattern>,
    pub body: Block,
    pub fallthrough: bool,
}

#[derive(Debug, Clone)]
pub enum SwitchPattern {
    Value(Expr),
    Range(Expr, Expr, bool),
    Wildcard,
    Bind(String),
    EnumCase {
        enum_name: Option<String>,
        case_name: String,
        bindings: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    ModAssign,
}

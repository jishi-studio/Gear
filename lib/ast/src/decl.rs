use crate::stmt::{Block, Stmt};
use crate::ty::Type;
use gear_basic::Span;

#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub enum Item {
    Func(FuncDecl),
    Stmt(Stmt),
}

#[derive(Debug, Clone)]
pub struct FuncDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<Type>,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub label: Option<String>,
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

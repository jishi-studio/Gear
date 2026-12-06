#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    String,
    Int,
    Double,
    Float,
    Bool,
    Character,
    Void,
    Custom(String),
    Optional(Box<Type>),
}

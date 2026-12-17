//! Abstract Syntax Tree for TeZ ---------------

// ---------------------------------------------

// Better to use Rust's own types
#[derive(Debug, PartialEq, Clone)]
pub enum Type {
    Bool,
    Text,
    Word,
    Num,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Param {
    name: String,
    ty: Option<Type>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Internals {
    Function {
        name: String,
        params: Vec<Param>,
        return_ty: Option<Type>,
        body: Vec<Internals>,
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    StringLit(String),
}

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum Stmt {
    Say {
        count: u32,
        text: Expression,
    },
    // Introduce Other Keywords
}


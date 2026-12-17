use crate::tokens::{Coordinate};

#[derive(Debug, Clone)]
pub enum Diagnostic {
    Warning(WarnType),
    Error(ErrType),
}

#[derive(Debug, Clone)]
pub(crate) enum WarnType {
    Memory,
    Runtime,
}

#[derive(Debug, Clone)]
pub(crate) enum ErrType {
    Syntax,
    Memory,
    Runtime,
    Unexpected,
}

pub(crate) enum Encounters {
    Tokenize,
    Parse,
    Compile,
}

pub(crate) struct InternalError {
    ty: Encounters,
    desc: String
}

#[derive(Debug, Clone)]
pub struct DiagnosticDef {
    ty: Diagnostic,
    loc: Coordinate,
    msg: String,
    note: Option<String>,
}

impl DiagnosticDef {

    // Define SyntaxErr, and other types of errors
    //
    
    pub fn error(ty: ErrType, loc: Coordinate, msg: impl Into<String>, note: impl Into<Option<String>>) -> Self {
        Self {
            ty: Diagnostic::Error(ty),
            msg: msg.into(),
            loc,
            note: note.into(),
        }
    }
    pub fn warning(loc: Coordinate, msg: impl Into<String>, note: impl Into<Option<String>>) -> Self {
        Self {
            ty: Diagnostic::Warning(WarnType::Runtime),
            msg: msg.into(),
            loc,
            note: note.into(),
        }
    }
}

#[derive(Debug)]
pub struct TokenizeError<'a> {
    ty: ErrType,
    loc: Coordinate,
    msg: Option<&'a str>
}

impl<'a> TokenizeError<'a> {
    pub fn lexing_rt_error(ty: ErrType, loc: Coordinate, msg: impl Into<Option<&'a str>>) -> Self {
        Self {
            ty,
            loc,
            msg: msg.into()
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsingError {
    ty: ErrType,
    loc: usize,
    msg: Option<String>
}

impl ParsingError {
    pub fn parsing_error(ty: ErrType, loc: usize, msg: impl Into<Option<String>>) -> Self {
        Self {
            ty,
            loc,
            msg: msg.into()
        }
    }
}

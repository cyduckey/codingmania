use crate::ast::{Stmt};


pub(crate) struct Compiler {
    stmt: Vec<Stmt>,
    compiled: bool,

}

impl Compiler {
    pub fn compile(&self, stmt: Stmt, compiled: bool) -> Result<(), DiagnosticDef> {
        match stmt {
            Stmt::Say {count, text} => {
                for _ in 0..count {
                    println!("{}", text);
                }
            }
        }
        Ok(())
    }
}


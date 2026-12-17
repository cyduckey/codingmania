//! Parser for TeZ ---------------------

// -------------------------------------

use crate::tokens::{WordDef, Word, Keywords, Coordinate};
use crate::ast::{Stmt, Expression};
use crate::error::{Diagnostic, ParsingError, WarnType, ErrType, Encounters, InternalError};


#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse_src(src: &str) -> Result<Vec<Stmt>, ParsingError>{
        let mut lexer = Lexer::new(src);
        let t = lexer.tokenize().expect("TOKENIZING...");
        let mut parser = Parser::new(&t);
        parser.parse_program()
    }
    #[test]
    fn tada() -> Result<(), ParsingError> {
        let stmts = parse_src(r#"say "hello buddy""#)?;
        println!("PARSED AST:\n{stmts:#?}");
        Ok(())
    }
}

// Rust Libs

const DEFAULT: usize = 1;  // Default printing times for `say "…"`. Otherwise, any num provided in `say(num) "…"`

#[derive(Debug, Clone)]
pub(crate) struct Parser<'a> {
    word: &'a [Word],
    cursor: usize,
}

// WORK of Parser: Construct and return the appropriate Stmt.
impl<'a> Parser<'a> {
    fn new(word: &'a [Word]) -> Self {
        Self{ 
            word,
            cursor: 0,
        }
    }
    
    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, ParsingError> {
        let mut stmts = Vec::new();
        while !self.is_at_end() {
            if self.check(WordDef::EOF) {
                break;
            }
            let stmt = self.parse_stmt()?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    pub fn parse_stmt(&mut self) -> Result<Stmt, ParsingError> {
        let is_say: bool = self.check(WordDef::Say);
        match is_say {
            true => return self.parse_say_stmt(),
            false => return Err(ParsingError::parsing_error(
                    ErrType::Syntax,
                    self.cursor,
                    "Unexpected token".to_string(),
                )),
        }
    }

    /// DEPRECATED!! OLD PARSER FOR SINGLE STMT ------- 
        /*let mut parsed = Vec::new();
        
        let tok = self.peek_word().ok_or_else(|| {
            DiagnosticDef::error(
                ErrType::Syntax,
                "Unexpected end of input",
                self.current_loc(),
                None,
            )
        })?;

        match &tok.kind {
            WordDef::Say => {
                self.parse_say_stmt();
            }
            _ => {
                DiagnosticDef::error(
                    ErrType::Syntax,
                    "Unexpected token",
                    self.current_loc(),
                    None,
                )
            }
        }

        parsed.push(self)
    }*/

    pub fn parse_say_stmt(&mut self) -> Result<Stmt, ParsingError> {
        self.eat_while_advance();

        let tok = self.peek_word().ok_or_else(|| {
            ParsingError::parsing_error(
                ErrType::Syntax,
                self.cursor,
                "Expected string literal after `say`".to_string(),
            )
        });

        let txt = match tok.unwrap().kind {
            WordDef::StringLit(ref txt) => Expression::StringLit(txt.to_string()),
            _ => {
                return Err(ParsingError::parsing_error(ErrType::Syntax, self.cursor, "expected a string after `say`".to_string()));
            }
        };
        self.eat_while_advance();
        Ok(Stmt::Say {
            count: 1,
            text: txt
        })

    }

    /// Primitives for Parser ---------------
    pub(crate) fn check(&self, expected: WordDef) -> bool {
        match self.word.get(self.cursor) {
            Some(current) => current.kind == expected,
            None => false,
        }
    }

    #[inline]
    pub(crate) fn peek_word(&self) -> Option<&Word> {
        self.word.get(self.cursor)
    }

    pub(crate) fn eat_while_advance(&mut self) -> Result<(), ParsingError> {
        match self.peek_word() {
            Some(_t) => {
                self.cursor += 1;
                Ok(())
            },
            None => Err(ParsingError::parsing_error(ErrType::Syntax, self.cursor, "Unexpected token(`fn eat_while_advance`)".to_string())),
        }    
    }

    #[inline]
    pub(crate) fn is_at_end(&self) -> bool {
        self.cursor >= self.word.len()
    }

    //*** problematic choice of the work of `expect` --- ***
    /*pub fn expect(&mut self, expected: &Word) -> Result<(), DiagnosticDef> {
        match self.word[self.cursor] {
           Some(act) if act == expected => {
            self.cursor +=1;
            Ok(())
           } else {
            DiagnosticDef::error(
                ErrType::Syntax,
                "Unexpected token",
                self.current_loc(),
                None
            );
           }
           Some(_) => DiagnosticDef::error(ErrType::Runtime, "Runtime error", self.current_loc(), None);
        }
    }
        */

    
}

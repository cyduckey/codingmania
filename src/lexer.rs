//! WIL BE CHANGED. CHECK WITH `hello.tez.txt` FOR THE FINAL VERSION
//! `use phf::phf_map;` CAN BE USED, SAME RUNTIME AS `match`, BUT IT NEEDS TO BE ADDED AS DEPENDENCY IN `Cargo.toml`
// ------------------------------
//! This loop reads the .tez source code and transforms it into a Vec<WordDef> containing your Say, Word, Number, LParen, RParen, and Stop Words.
// ------------------------------

#![allow(unreachable_patterns)]

use crate::tokens::{Word, WordDef, Coordinate};
use crate::error::{DiagnosticDef, Diagnostic, TokenizeError, ErrType, WarnType};

// Rust Libs
//use std::collections::HashMap;
//use std::sync::OnceLock;
//

/* USE `HashMap` like this:
    let keywords = HashMap::from([
    ("postpone", Keywords::Postpone),
    ("say",      Keywords::Say),
    ("wait",     Keywords::Wait),
    ("until",    Keywords::Until),
    ("unless",   Keywords::Unless),
    ("stop",     Keywords::Stop),
]);
*/

#[cfg(test)]
mod tests {
    use super::*;

    // TEST (A)
    #[test]
    fn test_say_lexing() {
        let mut lexer = Lexer::new("say");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(
            &tokens[0].kind,
            WordDef::Say
        ));
        println!("{:#?}", tokens);
    }

    // TEST (B)
    #[test]
    fn test_lex_string() {
        let mut lexer = Lexer::new("\"Hello Buddy\"");
        let t = lexer.tokenize().unwrap();

        assert!(matches!(
            &t[0].kind,
            WordDef::StringLit(text) if text == "Hello Buddy"
        ));
        println!("{:#?}", t);
    }

}

const EOF_CHAR: char = '\0';    // Character defining EOF. Easily comparable in peeking operation

pub struct Lexer<'a> {
    src: &'a str,
    cursor: usize,
    loc: Coordinate,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            cursor: 0,
            loc: Coordinate::default(),
        }
    }

    pub(crate) fn tokenize(&mut self) -> Result<Vec<Word>, TokenizeError<'a>> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace();
            if self.is_at_end() {
                tokens.push(Word {
                    kind: WordDef::EOF,
                    loc: self.loc,
                });
                break;
            }

            let start_loc = self.loc;
            let kind = match self.peek() {
                Some('(') => {
                    self.advance();
                    Word {kind: WordDef::LParen, loc: start_loc} //--- build `self.lex_paren()`
                },
                
                Some(')') => {
                    self.advance();
                    Word {kind: WordDef::RParen, loc: start_loc}
                },

                Some('"') => {
                    self.advance();
                    self.lex_string()?
                },
                Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                    self.lex_word_or_kw()? // lex_word_or_kw()
                },

                None => unreachable!(),
                //ch if ch.is_ascii_digit() => self.lex_digit(start_loc), // lex_digit()
                _ => return Err(TokenizeError::lexing_rt_error(ErrType::Unexpected, self.loc, "Unexpected encounter on tokenizing")),

            };
            tokens.push(kind);
            
        }
        Ok(tokens)
    }


    /// Replace these three checking fns into the built-ins `is_ascii_whitespace()`, `is_horizontal_whitespace()` and `is_ascii_alphabetic() || c == '_'`
    // Helper Functions -----------------

    #[inline(always)]
    pub fn is_escapable(c: char) -> bool {
        matches!(c, '\\' | '\'')
    }

    #[inline(always)]
    pub fn is_at_end(&self) -> bool {
        self.cursor >= self.src.len()
    }

    #[inline(always)]
    pub fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if !Self::is_whitespace(&ch) {
                break;
            }
            self.advance();
        }
    }
    /* ---- Took directly from rustc_lexer/lib.rs --- */
    /// True if `c` is considered a whitespace according to Rust language definition.
    /// See [Rust language reference](https://doc.rust-lang.org/reference/whitespace.html)
    /// for definitions of these classes.
    pub fn is_whitespace(c: &char) -> bool {
        // This is Pattern_White_Space.
        //
        // Note that this set is stable (ie, it doesn't change with different
        // Unicode versions), so it's ok to just hard-code the values.

        matches!(
            c,
            // End-of-line characters
            | '\u{000A}' // line feed (\n)
            | '\u{000B}' // vertical tab
            | '\u{000C}' // form feed
            | '\u{000D}' // carriage return (\r)
            | '\u{0085}' // next line (from latin1)
            | '\u{2028}' // LINE SEPARATOR
            | '\u{2029}' // PARAGRAPH SEPARATOR

            // `Default_Ignorable_Code_Point` characters
            | '\u{200E}' // LEFT-TO-RIGHT MARK
            | '\u{200F}' // RIGHT-TO-LEFT MARK

            // Horizontal space characters
            | '\u{0009}'   // tab (\t)
            | '\u{0020}' // space
        )
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.src.get(self.cursor..)?.chars().next()
    }

    pub(crate) fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        let size = c.len_utf8();
        self.cursor += size;
        
        if c == '\n' {
            self.loc.ln += 1;
            self.loc.col = 1;
        } else {
            self.loc.col += 1;
        }
        Some(c)
    }

    /*
    fn lex_paren(&mut self) -> Result<'_, TokenizeError<'a>> {

    }*/

    fn lex_string(&mut self) -> Result<Word, TokenizeError<'a>> {
        let start_loc = self.loc;
        let mut text = String::new();
        while let Some(ch) = self.advance() {
            if ch == '"' {
                return Ok(Word {
                    kind: WordDef::StringLit(text),
                    loc: start_loc,
                });
            }
            text.push(ch);
        }
        return Err(TokenizeError::lexing_rt_error(ErrType::Syntax, self.loc, "Syntax error in using quoted strings"));
    }

    fn lex_word_or_kw(&mut self) -> Result<Word, TokenizeError<'a>> {
        let mut txt = String::new();
        let start_loc = self.loc;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                txt.push(self.advance().unwrap());
            } else {
                break;
            }   
        }
        match txt.as_str() {
                "say" => Ok(Word {
                    kind: WordDef::Say, 
                    loc: start_loc
                }),
                _ => Err(TokenizeError::lexing_rt_error(
                    ErrType::Unexpected,
                    start_loc,
                    "Unexpected error on lexing unexpected token"
                )),
        }
    }

    /*fn lex_digit() -> Result<WordDef, TokenizeError> {
        //
    }*/

}


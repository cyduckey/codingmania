//! Multifunction Eligibility Library
/* A token library for multifunctioning tokens, 
    e.g. `WaitUntil` which covers `wait until ...` statement.
*/

pub(crate) enum MelDef {
    WaitUntil,  // `wait until`
    ThenWait,   // `then wait`
    ThenStop,
    UnlessStop,

}

pub(crate) struct Mel {
    ty: MelDef,
    current_word: usize,
    prev_word: usize,
    eaten: bool,
}
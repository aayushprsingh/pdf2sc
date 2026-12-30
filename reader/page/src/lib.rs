//! What the web page asks about a PDF (#303): the sizes of one page with their places and doubts, and the lines for the builder. All
//! of it comes from the library in `reader/`; here it only gets the form that the page shows. The page puts the file where `room`
//! says, calls `read_page`, and finds the answer at `said`, as JSON in UTF-8.
//! Provenance: original code, after `plugin/page/src/lib.rs`, of this repository.

pub mod answer;
mod assumed;
mod picture;
mod sheet;
mod size;

use std::cell::RefCell;

thread_local! {
    static ASKED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SAID: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for a file of `length` bytes, and says where the page has to put it.
#[unsafe(no_mangle)]
pub extern "C" fn room(length: usize) -> *mut u8 {
    ASKED.with_borrow_mut(|asked| {
        *asked = vec![0; length];
        asked.as_mut_ptr()
    })
}

/// Reads page `number` of the file, from 0. Says how many bytes the answer has.
#[unsafe(no_mangle)]
pub extern "C" fn read_page(number: usize) -> usize {
    let answer = answer::answer(ASKED.take(), number).to_string();
    SAID.with_borrow_mut(|said| {
        *said = answer.into();
        said.len()
    })
}

/// Where the answer stands.
#[unsafe(no_mangle)]
pub extern "C" fn said() -> *const u8 {
    SAID.with_borrow(|said| said.as_ptr())
}

use std::ffi::{CStr, c_char};

pub fn c_string_pointers<'a>(c_strings: impl IntoIterator<Item = &'a CStr>) -> Vec<*const c_char> {
    c_strings
        .into_iter()
        .map(|c_string| c_string.as_ptr())
        .collect::<Vec<*const c_char>>()
}

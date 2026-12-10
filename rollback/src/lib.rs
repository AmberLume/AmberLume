mod rewrite;

use crate::rewrite::rewrite_function::rewrite_function;
use proc_macro::TokenStream;
use proc_macro2::Span;
use syn::{Error, ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn rollback(attribute: TokenStream, item: TokenStream) -> TokenStream {
    if !attribute.is_empty() {
        return Error::new(Span::call_site(), "#[rollback] takes no arguments")
            .to_compile_error()
            .into();
    }

    let mut function = parse_macro_input!(item as ItemFn);

    match rewrite_function(&mut function) {
        Ok(()) => quote::quote!(#function).into(),
        Err(error) => error.to_compile_error().into(),
    }
}

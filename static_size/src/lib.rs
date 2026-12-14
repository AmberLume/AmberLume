use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Error, Expr, ItemStruct, parse_macro_input};

#[proc_macro_attribute]
pub fn static_size(attribute: TokenStream, item: TokenStream) -> TokenStream {
    if attribute.is_empty() {
        return Error::new(Span::call_site(), "#[static_size] takes the size in bytes: #[static_size(128)]")
            .to_compile_error()
            .into();
    }

    let size = parse_macro_input!(attribute as Expr);
    let structure = parse_macro_input!(item as ItemStruct);

    if !structure.generics.params.is_empty() {
        return Error::new_spanned(&structure.generics, "#[static_size] takes a struct without generic parameters")
            .to_compile_error()
            .into();
    }

    let name = &structure.ident;
    let message = format!("{} must be exactly {} bytes", name, quote!(#size));

    quote! {
        #structure

        const _: () = assert!(::core::mem::size_of::<#name>() == #size, #message);
    }
    .into()
}

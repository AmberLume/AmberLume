use proc_macro2::{TokenStream, TokenTree};

pub(crate) fn has_rollback(tokens: &TokenStream) -> bool {
    let mut previous_is_rollback = false;

    for token in tokens.clone() {
        match token {
            TokenTree::Punct(punct) if previous_is_rollback && punct.as_char() == '!' => return true,
            TokenTree::Group(group) if has_rollback(&group.stream()) => return true,
            TokenTree::Ident(ident) => {
                previous_is_rollback = ident == "rollback";

                continue;
            }
            _ => {}
        }

        previous_is_rollback = false;
    }

    false
}

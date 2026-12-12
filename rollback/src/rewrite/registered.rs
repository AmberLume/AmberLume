use syn::{Expr, Ident};

#[derive(Clone)]
pub(crate) struct Registered {
    pub(crate) name: Ident,
    pub(crate) destroy: Expr,
}

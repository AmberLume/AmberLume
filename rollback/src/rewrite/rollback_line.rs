use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Error, Expr, ExprMacro, Ident, Pat, Stmt, Token};

pub(crate) struct RollbackLine {
    pub(crate) name: Ident,
    pub(crate) create: Expr,
    pub(crate) destroy: Expr,
}

impl RollbackLine {
    pub(crate) fn find(statement: &Stmt) -> syn::Result<Option<Self>> {
        let Stmt::Local(local) = statement else {
            return Ok(None);
        };
        let Some(init) = &local.init else {
            return Ok(None);
        };
        let Expr::Macro(ExprMacro { mac, .. }) = init.expr.as_ref() else {
            return Ok(None);
        };

        if !mac.path.is_ident("rollback") {
            return Ok(None);
        }

        if init.diverge.is_some() {
            return Err(Error::new(local.span(), "a rollback has no `else` branch"));
        }

        let name = match &local.pat {
            Pat::Ident(pat) if pat.subpat.is_none() => pat.ident.clone(),
            Pat::Type(typed) => match typed.pat.as_ref() {
                Pat::Ident(pat) if pat.subpat.is_none() => pat.ident.clone(),
                other => return Err(Error::new(other.span(), "a rollback binds one name")),
            },
            other => return Err(Error::new(other.span(), "a rollback binds one name")),
        };

        let arguments = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)?;

        if arguments.len() != 2 {
            return Err(Error::new(
                mac.span(),
                "rollback!(create, destroy) takes how to create the value and how to destroy it",
            ));
        }

        let mut arguments = arguments.into_iter();

        match (arguments.next(), arguments.next()) {
            (Some(create), Some(destroy)) => Ok(Some(Self {
                name,
                create,
                destroy,
            })),
            _ => Err(Error::new(mac.span(), "rollback!(create, destroy) takes two expressions")),
        }
    }
}

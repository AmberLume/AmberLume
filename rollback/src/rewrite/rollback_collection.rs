use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Error, Expr, ExprMacro, Ident, Macro, Pat, Stmt, StmtMacro, Token, Type};

pub(crate) struct RollbackCollection {
    pub(crate) name: Ident,
    pub(crate) annotation: Type,
    pub(crate) pattern: Pat,
    pub(crate) iterator: Expr,
    pub(crate) statements: Vec<Stmt>,
    pub(crate) create: Expr,
    pub(crate) destroy: Expr,
}

impl RollbackCollection {
    pub(crate) fn find(statement: &Stmt) -> syn::Result<Option<Self>> {
        let Stmt::Local(local) = statement else {
            return Ok(None);
        };
        let Some(init) = &local.init else {
            return Ok(None);
        };
        let Expr::MethodCall(collect) = init.expr.as_ref() else {
            return Ok(None);
        };

        if collect.method != "collect" || !collect.args.is_empty() {
            return Ok(None);
        }

        let Expr::MethodCall(map) = collect.receiver.as_ref() else {
            return Ok(None);
        };

        if map.method != "map" || map.args.len() != 1 {
            return Ok(None);
        }

        let Expr::Closure(closure) = &map.args[0] else {
            return Ok(None);
        };

        let (statements, mac) = match closure.body.as_ref() {
            Expr::Macro(ExprMacro { mac, .. }) => (Vec::new(), mac),
            Expr::Block(block) => match block.block.stmts.split_last() {
                Some((Stmt::Expr(Expr::Macro(ExprMacro { mac, .. }), None), rest)) => (rest.to_vec(), mac),
                Some((
                    Stmt::Macro(StmtMacro {
                        mac,
                        semi_token: None,
                        ..
                    }),
                    rest,
                )) => (rest.to_vec(), mac),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };

        if !mac.path.is_ident("rollback") {
            return Ok(None);
        }

        if init.diverge.is_some() {
            return Err(Error::new(local.span(), "a rollback has no `else` branch"));
        }

        let Pat::Type(typed) = &local.pat else {
            return Err(Error::new(
                local.pat.span(),
                "a rollback over a collection needs its type: `let name: Vec<T> = iterator.map(|…| rollback!(…)).collect();`",
            ));
        };
        let Pat::Ident(pat) = typed.pat.as_ref() else {
            return Err(Error::new(typed.pat.span(), "a rollback binds one name"));
        };

        if pat.subpat.is_some() {
            return Err(Error::new(pat.span(), "a rollback binds one name"));
        }

        if closure.inputs.len() != 1 {
            return Err(Error::new(closure.inputs.span(), "the closure of `map` takes one item"));
        }

        let pattern = match &closure.inputs[0] {
            Pat::Type(typed) => typed.pat.as_ref().clone(),
            other => other.clone(),
        };

        let (create, destroy) = Self::arguments(mac)?;

        Ok(Some(Self {
            name: pat.ident.clone(),
            annotation: typed.ty.as_ref().clone(),
            pattern,
            iterator: map.receiver.as_ref().clone(),
            statements,
            create,
            destroy,
        }))
    }

    fn arguments(mac: &Macro) -> syn::Result<(Expr, Expr)> {
        let arguments = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)?;
        let mut arguments = arguments.into_iter();

        match (arguments.next(), arguments.next(), arguments.next()) {
            (Some(create), Some(destroy), None) => Ok((create, destroy)),
            _ => Err(Error::new(
                mac.span(),
                "rollback!(create, |item| destroy) takes how to create an item and how to destroy it",
            )),
        }
    }
}

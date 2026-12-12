use crate::rewrite::has_question_mark::has_question_mark;
use crate::rewrite::has_rollback::has_rollback;
use crate::rewrite::registered::Registered;
use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{Error, Expr, ExprCall, ExprMacro, Ident, Item, Macro, Stmt, parse_quote_spanned};

const MISPLACED: &str = "rollback! goes only as `let name = rollback!(create, destroy);` at the top of the function";
const IN_CLOSURE: &str = "rollback! goes into a closure only as `let name: Vec<T> = iterator.map(|…| rollback!(create, |item| destroy)).collect();`";
const HIDDEN_QUESTION_MARK: &str = "a `?` inside another macro skips the rollback: take it out of the macro";

pub(crate) struct Rewriter<'a> {
    stack: &'a [Registered],
    error: Option<Error>,
}

impl<'a> Rewriter<'a> {
    pub(crate) fn create(stack: &'a [Registered]) -> Self {
        Self { stack, error: None }
    }

    pub(crate) fn finish(self) -> syn::Result<()> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn check_macro(&mut self, mac: &Macro) {
        if mac.path.is_ident("rollback") {
            self.error.get_or_insert_with(|| Error::new(mac.span(), MISPLACED));
        } else if !self.stack.is_empty() && has_question_mark(&mac.tokens) {
            self.error.get_or_insert_with(|| Error::new(mac.span(), HIDDEN_QUESTION_MARK));
        }
    }
}

impl VisitMut for Rewriter<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Closure(_) | Expr::Async(_) => {
                if has_rollback(&quote::ToTokens::to_token_stream(expr)) {
                    self.error.get_or_insert_with(|| Error::new(expr.span(), IN_CLOSURE));
                }

                return;
            }
            Expr::Macro(ExprMacro { mac, .. }) => {
                self.check_macro(mac);

                return;
            }
            _ => {}
        }

        visit_mut::visit_expr_mut(self, expr);

        if self.stack.is_empty() {
            return;
        }

        let destroys = self
            .stack
            .iter()
            .rev()
            .map(|registered| &registered.destroy)
            .collect::<Vec<_>>();
        let value = Ident::new("value", Span::mixed_site());
        let error = Ident::new("error", Span::mixed_site());

        match expr {
            Expr::Try(attempt) => {
                let inner = &attempt.expr;

                *expr = parse_quote_spanned! { Span::mixed_site() =>
                    match #inner {
                        ::core::result::Result::Ok(#value) => #value,
                        ::core::result::Result::Err(#error) => {
                            #( #destroys; )*
                            return ::core::result::Result::Err(::core::convert::From::from(#error));
                        }
                    }
                };
            }
            Expr::Return(returned) => {
                let Some(Expr::Call(ExprCall { func, args, .. })) = returned.expr.as_deref() else {
                    return;
                };
                let Expr::Path(path) = func.as_ref() else {
                    return;
                };

                if args.len() != 1
                    || path
                        .path
                        .segments
                        .last()
                        .is_none_or(|segment| segment.ident != "Err")
                {
                    return;
                }

                let failure = &args[0];

                *expr = parse_quote_spanned! { Span::mixed_site() =>
                    {
                        let #error = #failure;
                        #( #destroys; )*
                        return ::core::result::Result::Err(#error);
                    }
                };
            }
            _ => {}
        }
    }

    fn visit_stmt_mut(&mut self, statement: &mut Stmt) {
        if let Stmt::Macro(macro_statement) = statement {
            self.check_macro(&macro_statement.mac);

            return;
        }

        visit_mut::visit_stmt_mut(self, statement);
    }

    fn visit_item_mut(&mut self, _: &mut Item) {}
}

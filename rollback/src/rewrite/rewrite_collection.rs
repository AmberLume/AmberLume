use crate::rewrite::registered::Registered;
use crate::rewrite::rewriter::Rewriter;
use crate::rewrite::rollback_collection::RollbackCollection;
use crate::rewrite::rollback_line::RollbackLine;
use proc_macro2::Span;
use syn::visit_mut::VisitMut;
use syn::{Expr, Ident, parse_quote_spanned};

pub(crate) fn rewrite_collection(mut collection: RollbackCollection, stack: &[Registered]) -> syn::Result<RollbackLine> {
    let items = Ident::new("items", Span::mixed_site());
    let item = Ident::new("item", Span::mixed_site());
    let destroy_each = Ident::new("destroy_each", Span::mixed_site());

    let mut rewriter = Rewriter::create(stack);
    rewriter.visit_expr_mut(&mut collection.iterator);
    rewriter.finish()?;

    let destroy = &collection.destroy;
    let mut inner = stack.to_vec();
    inner.push(Registered {
        name: items.clone(),
        destroy: parse_quote_spanned! { Span::mixed_site() =>
            {
                fn #destroy_each<T>(#items: ::std::vec::Vec<T>, mut destroy: impl FnMut(T)) {
                    for #item in #items.into_iter().rev() {
                        destroy(#item);
                    }
                }

                #destroy_each(#items, #destroy)
            }
        },
    });

    let mut rewriter = Rewriter::create(&inner);

    for statement in collection.statements.iter_mut() {
        rewriter.visit_stmt_mut(statement);
    }

    rewriter.visit_expr_mut(&mut collection.create);
    rewriter.finish()?;

    let RollbackCollection {
        name,
        annotation,
        pattern,
        iterator,
        statements,
        create,
        destroy,
    } = collection;

    let iterator = match iterator {
        Expr::Paren(paren) => *paren.expr,
        other => other,
    };

    Ok(RollbackLine {
        create: parse_quote_spanned! { Span::mixed_site() =>
            {
                let mut #items: #annotation = ::core::default::Default::default();

                for #pattern in #iterator {
                    #( #statements )*

                    let #item = #create;

                    #items.push(#item);
                }

                #items
            }
        },
        destroy: parse_quote_spanned! { Span::mixed_site() =>
            {
                fn #destroy_each<T>(#items: ::std::vec::Vec<T>, mut destroy: impl FnMut(T)) {
                    for #item in #items.into_iter().rev() {
                        destroy(#item);
                    }
                }

                #destroy_each(#name, #destroy)
            }
        },
        name,
    })
}

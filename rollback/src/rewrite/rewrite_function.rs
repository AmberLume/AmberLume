use crate::rewrite::bound_names::bound_names;
use crate::rewrite::registered::Registered;
use crate::rewrite::rewrite_collection::rewrite_collection;
use crate::rewrite::rewriter::Rewriter;
use crate::rewrite::rollback_collection::RollbackCollection;
use crate::rewrite::rollback_line::RollbackLine;
use syn::visit_mut::VisitMut;
use syn::{Error, ItemFn, Stmt};

pub(crate) fn rewrite_function(function: &mut ItemFn) -> syn::Result<()> {
    let mut stack: Vec<Registered> = Vec::new();

    for statement in function.block.stmts.iter_mut() {
        if let Stmt::Local(local) = statement {
            for name in bound_names(&local.pat) {
                if stack.iter().any(|registered| registered.name == name) {
                    return Err(Error::new(
                        name.span(),
                        format!("`{name}` is held by a rollback above; shadowing it would make the rollback destroy another value"),
                    ));
                }
            }
        }

        let line = match (RollbackLine::find(statement)?, RollbackCollection::find(statement)?) {
            (Some(mut line), _) => {
                let mut rewriter = Rewriter::create(&stack);
                rewriter.visit_expr_mut(&mut line.create);
                rewriter.finish()?;

                line
            }
            (None, Some(collection)) => rewrite_collection(collection, &stack)?,
            (None, None) => {
                let mut rewriter = Rewriter::create(&stack);
                rewriter.visit_stmt_mut(statement);
                rewriter.finish()?;

                continue;
            }
        };

        if let Stmt::Local(local) = statement
            && let Some(init) = &mut local.init
        {
            *init.expr = line.create;
        }

        stack.push(Registered {
            name: line.name,
            destroy: line.destroy,
        });
    }

    Ok(())
}

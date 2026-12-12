use syn::{Ident, Pat};

pub(crate) fn bound_names(pattern: &Pat) -> Vec<Ident> {
    match pattern {
        Pat::Ident(pat) => {
            let mut names = vec![pat.ident.clone()];

            if let Some((_, sub)) = &pat.subpat {
                names.extend(bound_names(sub));
            }

            names
        }
        Pat::Type(typed) => bound_names(&typed.pat),
        Pat::Tuple(tuple) => tuple.elems.iter().flat_map(bound_names).collect(),
        Pat::TupleStruct(tuple) => tuple.elems.iter().flat_map(bound_names).collect(),
        Pat::Struct(structure) => structure
            .fields
            .iter()
            .flat_map(|field| bound_names(&field.pat))
            .collect(),
        Pat::Reference(reference) => bound_names(&reference.pat),
        Pat::Slice(slice) => slice.elems.iter().flat_map(bound_names).collect(),
        Pat::Or(or) => or.cases.iter().flat_map(bound_names).collect(),
        Pat::Paren(paren) => bound_names(&paren.pat),
        _ => Vec::new(),
    }
}

//! What the macros share: an op set's lifetime, an op's variant

use syn::{GenericParam, Generics, Ident, Lifetime, Type};

/// The one lifetime an op enum may take (`CfDialect<'a>`), or none
pub(crate) fn lifetime_of(g: &Generics) -> syn::Result<Option<Lifetime>> {
    let mut lt = None;
    for p in &g.params {
        match p {
            GenericParam::Lifetime(l) if lt.is_none() => lt = Some(l.lifetime.clone()),
            _ => return Err(syn::Error::new_spanned(p, "an op set takes one lifetime at most, and no type or const parameter")),
        }
    }
    Ok(lt)
}

/// The name of the variant of op type `t`: its last path segment
pub(crate) fn variant_of(t: &Type) -> syn::Result<Ident> {
    match t {
        Type::Path(p) if p.qself.is_none() => Ok(p.path.segments.last().unwrap().ident.clone()),
        _ => Err(syn::Error::new_spanned(t, "an op is a struct, named by its path")),
    }
}


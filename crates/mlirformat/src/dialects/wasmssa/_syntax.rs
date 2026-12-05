#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from wasmssa_ops.rs ----

pub(super) const LOCAL: &str = "<local ref to ";

/// `t` of `!wasmssa<local ref to t>`
pub(super) fn local_of<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    let Type::Extended(e) = t else { return None };
    let inner = e.body.as_deref()?.strip_prefix(LOCAL)?.strip_suffix('>')?;
    (e.name == "wasmssa").then(|| crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(inner, |p| p.ty()).ok().map(|t| t.owned())).flatten()
}

pub(super) fn local<'a>(t: &Type<'a>) -> Type<'a> {
    Type::Extended(Box::new(Extended { name: Str::Borrowed("wasmssa"), body: Some(Str::Owned(format!("{LOCAL}{t}>"))), params: Vec::new() }))
}

/// The text of a string attribute
pub(super) fn str_of<'s>(a: &'s Attribute<'_>) -> Option<&'s str> {
    match a {
        Attribute::Str { lit, ty: None } => Some(lit),
        _ => None,
    }
}

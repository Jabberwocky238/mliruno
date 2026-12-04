#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from wasmssa_ops.rs ----

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub fn templates() -> Vec<Template> {
    alloc::vec![by_hand(wasmssa::FuncOp::template(), parse_func, print_func)]
}

pub(super) const LOCAL: &str = "<local ref to ";

#[cfg(any())] // phase 4 2c: gated
/// `t` of `!wasmssa<local ref to t>`
pub(super) fn local_of<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    let Type::Extended(e) = t else { return None };
    let inner = e.body.as_deref()?.strip_prefix(LOCAL)?.strip_suffix('>')?;
    (e.name == "wasmssa").then(|| crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(inner, |p| p.ty()).ok().map(|t| t.owned())).flatten()
}

pub(super) fn local<'a>(t: &Type<'a>) -> Type<'a> {
    Type::Extended(Box::new(Extended { name: Str::Borrowed("wasmssa"), body: Some(Str::Owned(format!("{LOCAL}{t}>"))), params: Vec::new() }))
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The function type of `op`, `functionType`, as `function_type` with the arguments' types
pub(super) fn rename<'a>(op: &mut Operation<'a>, from: &str, to: &'static str) {
    if let Some(Attribute::Dict(d)) = &mut op.properties {
        for a in d.iter_mut().filter(|a| a.name == from) {
            a.name = Str::Borrowed(to);
        }
        d.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_func<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let mut op = hand::parse_func(p, "wasmssa.func", None, &["exported"], &mut |_| Ok(Vec::new()))?;
    rename(&mut op, "function_type", "functionType");
    if let Some(Attribute::Dict(d)) = &mut op.properties
        && let Some(NamedAttr { value: Some(Attribute::Type(Type::Function(ty))), .. }) = d.iter_mut().find(|a| a.name == "functionType")
    {
        for t in &mut ty.inputs {
            if let Some(inner) = local_of(t) {
                *t = inner;
            }
        }
    }
    Ok(op)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_func<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let Attribute::Type(Type::Function(ty)) = prop(op, "functionType")? else { return None };
    let mut shown = op.clone();
    let inputs = ty.inputs.iter().map(local).collect();
    if let Some(Attribute::Dict(d)) = &mut shown.properties
        && let Some(a) = d.iter_mut().find(|a| a.name == "functionType")
    {
        a.value = Some(Attribute::Type(Type::Function(Box::new(FunctionType { inputs, results: ty.results.clone() }))));
    }
    rename(&mut shown, "functionType", "function_type");
    hand::print_func(&shown, p, None, &["exported"], &[], &|_| Ok(()))
}

/// The text of a string attribute
pub(super) fn str_of<'s>(a: &'s Attribute<'_>) -> Option<&'s str> {
    match a {
        Attribute::Str { lit, ty: None } => Some(lit),
        _ => None,
    }
}

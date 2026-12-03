//! The wasmssa ops of a custom form of MLIR's C++: `wasmssa.func`, a function whose arguments
//! are references to the locals of its parameters

use super::hand::{self, by_hand, prop};
use crate::common::{Attribute, Extended, FunctionType, NamedAttr, Operation, Str, Template, Type};
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::{mlir, wasmssa};
use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;

pub fn templates() -> Vec<Template> {
    alloc::vec![by_hand(wasmssa::FuncOp::template(), parse_func, print_func)]
}

const LOCAL: &str = "<local ref to ";

/// `t` of `!wasmssa<local ref to t>`
fn local_of<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    let Type::Extended(e) = t else { return None };
    let inner = e.body.as_deref()?.strip_prefix(LOCAL)?.strip_suffix('>')?;
    (e.name == "wasmssa").then(|| Parser::read(inner, |p| p.ty()).ok().map(|t| t.owned())).flatten()
}

fn local<'a>(t: &Type<'a>) -> Type<'a> {
    Type::Extended(Box::new(Extended { name: Str::Borrowed("wasmssa"), body: Some(Str::Owned(format!("{LOCAL}{t}>"))), params: Vec::new() }))
}

/// The function type of `op`, `functionType`, as `function_type` with the arguments' types
fn rename<'a>(op: &mut Operation<'a>, from: &str, to: &'static str) {
    if let Some(Attribute::Dict(d)) = &mut op.properties {
        for a in d.iter_mut().filter(|a| a.name == from) {
            a.name = Str::Borrowed(to);
        }
        d.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

fn parse_func<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

/// `wasmssa.local of type i32` (WasmSSAOps.td): the result `!wasmssa<local ref to i32>`
#[mlir::op("wasmssa.local", custom, results(result))]
pub struct LocalOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub result: Type<'a>,
}

impl crate::common::Print for LocalOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        use crate::common::Op;
        use core::fmt::Write;
        let Attribute::Type(t) = &self.type_ else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " of type {t}")?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for LocalOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        use crate::common::Op;
        p.expect_lit("of")?;
        p.expect_lit("type")?;
        let t = p.ty()?;
        let attrs = p.opt_dict()?;
        let result = match Parser::read(&format!("!wasmssa<local ref to {t}>"), |q| q.ty()) {
            Ok(r) => r.owned(),
            Err(e) => return p.err(format!("{e:?}")),
        };
        let op = LocalOp { type_: Attribute::Type(t), result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

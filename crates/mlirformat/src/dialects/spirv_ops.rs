//! The spirv ops of a custom form of MLIR's C++: `spirv.module` and `spirv.func`

use super::hand::{self, by_hand, named, prop, split, str_of, visible};
use crate::common::{Attribute, Operation, Str, Template};
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::spirv;
use alloc::vec::Vec;
use core::fmt::{self, Write};

pub fn templates() -> Vec<Template> {
    alloc::vec![by_hand(spirv::ModuleOp::template(), parse_module, print_module), by_hand(spirv::FuncOp::template(), parse_func, print_func)]
}

/// `spirv.module [@name] Logical GLSL450 [requires #spirv.vce<..>] [attributes {..}] { .. }`
fn parse_module<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let mut props = Vec::new();
    if p.at(b'@') {
        let name = p.sym_name()?;
        props.push(named("sym_name", Attribute::str(&name)));
    }
    let addressing = p.ident()?;
    props.push(named("addressing_model", Attribute::dialect_with("spirv.addressing_model", addressing)));
    let memory = p.ident()?;
    props.push(named("memory_model", Attribute::dialect_with("spirv.memory_model", memory)));
    if p.eat_kw("requires") {
        props.push(named("vce_triple", p.attr()?));
    }
    let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    let body = p.region()?;
    let (properties, attributes) = split(p, "spirv.module", props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed("spirv.module"), properties, attributes, regions: alloc::vec![body], loc, ..Operation::default() })
}

fn print_module(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [body] = op.regions.as_slice() else { return None };
    let addressing = prop(op, "addressing_model")?.case_of("spirv.addressing_model")?;
    let memory = prop(op, "memory_model")?.case_of("spirv.memory_model")?;
    let sym_name = match prop(op, "sym_name") {
        Some(a) => Some(str_of(a)?),
        None => None,
    };
    let vce = prop(op, "vce_triple");
    let attrs = visible(op, &["sym_name", "addressing_model", "memory_model", "vce_triple"]);
    Some((|| {
        p.op_name(&op.name)?;
        if let Some(n) = sym_name {
            p.write_char(' ')?;
            p.sym_name(n)?;
        }
        write!(p, " {addressing} {memory}")?;
        if let Some(v) = vce {
            write!(p, " requires {v}")?;
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region(*body, false)?;
        p.loc(&op.loc)
    })())
}

/// `spirv.func @f(%a: t) -> t "None" [attributes {..}] { .. }`
fn parse_func<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    hand::parse_func(p, "spirv.func", None, &[], &mut |p| {
        let control = p.string()?;
        Ok(alloc::vec![named("function_control", Attribute::dialect_with("spirv.function_control", control))])
    })
}

fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let control = prop(op, "function_control")?.case_of("spirv.function_control")?;
    hand::print_func(op, p, None, &[], &["function_control"], &|p| write!(p, " \"{control}\""))
}

//! The transform ops of a custom form of MLIR's C++, and the function-like ops of other
//! dialects that read as MLIR's function interface

use super::hand;
use crate::common::{FunctionType, Operation, Template, Type};
use crate::parser::{Parser, R};
use crate::printer::Printer;
use alloc::string::String;
use core::fmt::{self, Write};
use crate::{r#async, emitc, ml_program, pdl_interp, transform};
use alloc::vec::Vec;

pub fn templates() -> Vec<Template> {
    alloc::vec![
        hand::func::<transform::NamedSequenceOp<'static>>(transform::NamedSequenceOp::template()),
        hand::func::<r#async::FuncOp<'static>>(r#async::FuncOp::template()),
        hand::func::<emitc::FuncOp<'static>>(emitc::FuncOp::template()),
        hand::func::<ml_program::FuncOp<'static>>(ml_program::FuncOp::template()),
        hand::func::<pdl_interp::FuncOp<'static>>(pdl_interp::FuncOp::template()),
        hand::by_hand(pdl_interp::ForEachOp::template(), parse_foreach, print_foreach),
    ]
}

/// `pdl_interp.foreach %x : T in %range { .. } {attrs} -> ^next`: the loop variable the entry
/// block's argument, the range `!pdl.range<T>`
fn parse_foreach<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let name = String::from(p.sigil('%')?);
    p.expect(":")?;
    let elem = p.ty()?;
    p.expect_lit("in")?;
    let range = p.value()?;
    let elem_text = alloc::format!("{elem}");
    let range_ty = Type::try_from(alloc::format!("!pdl.range<{}>", elem_text.trim_start_matches("!pdl.")).as_str()).or_else(|e| p.err(e.msg))?.owned();
    let body = p.region()?;
    hand::bind_entry(p, body, alloc::vec![name], core::slice::from_ref(&elem));
    let dict = p.opt_dict()?;
    p.expect("->")?;
    let next = p.successor()?;
    let (properties, attributes) = hand::split(p, "pdl_interp.foreach", Vec::new(), dict);
    let loc = p.opt_loc()?;
    Ok(Operation {
        name: "pdl_interp.foreach".into(),
        operands: alloc::vec![range],
        successors: alloc::vec![next],
        properties,
        attributes,
        regions: alloc::vec![body],
        ty: FunctionType { inputs: alloc::vec![range_ty], results: Vec::new() },
        loc,
        ..Operation::default()
    })
}

fn print_foreach(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let ([range], [body], [next]) = (op.operands.as_slice(), op.regions.as_slice(), op.successors.as_slice()) else { return None };
    let [arg] = p.entry_args(*body)?.try_into().ok()?;
    let attrs = hand::visible(op, &[]);
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.value(arg.value)?;
        write!(p, " : {} in ", arg.ty)?;
        p.value(*range)?;
        p.write_char(' ')?;
        p.region(*body, false)?;
        p.attr_dict("", &attrs, &[])?;
        p.write_str(" -> ")?;
        p.successor(*next)?;
        p.loc(&op.loc)
    })())
}

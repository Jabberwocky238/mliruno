#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;

// ---- from transform_ops.rs ----

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub fn templates() -> Vec<Template> {
    alloc::vec![
        hand::func::<transform::NamedSequenceOp<'static>>(transform::NamedSequenceOp::template()),
        hand::func::<r#async::FuncOp<'static>>(r#async::FuncOp::template()),
        hand::func::<emitc::FuncOp<'static>>(emitc::FuncOp::template()),
        hand::func::<ml_program::FuncOp<'static>>(ml_program::FuncOp::template()),
        hand::func::<ml_program::SubgraphOp<'static>>(ml_program::SubgraphOp::template()),
        hand::func::<pdl_interp::FuncOp<'static>>(pdl_interp::FuncOp::template()),
        hand::by_hand(pdl_interp::ForEachOp::template(), parse_foreach, print_foreach),
    ]
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `pdl_interp.foreach %x : T in %range { .. } {attrs} -> ^next`: the loop variable the entry
/// block's argument, the range `!pdl.range<T>`
pub(super) fn parse_foreach<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let name = String::from(p.sigil('%')?);
    p.expect(":")?;
    let elem = p.ty()?;
    p.expect_lit("in")?;
    let range = p.value()?;
    let elem_text = alloc::format!("{elem}");
    let range_ty = Type::from_text(alloc::format!("!pdl.range<{}>", elem_text.trim_start_matches("!pdl.")).as_str()).or_else(|e| p.err(e.msg))?.owned();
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_foreach<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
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

pub(super) const YIELD_COUNT: &str = "expected terminator to have as many operands as the parent op has results";

/// The last op of region `r`'s first block, and that block's argument count
pub(super) fn body<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, r: usize) -> Option<(Option<mlircontext::OpId>, usize)> {
    let b = *ssa.blocks(*ssa.regions(op).get(r)?).first()?;
    Some((ssa.last_op(b), ssa.args(b).len()))
}

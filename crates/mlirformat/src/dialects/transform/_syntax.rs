#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;

// ---- from transform_ops.rs ----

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

pub(super) const YIELD_COUNT: &str = "expected terminator to have as many operands as the parent op has results";

/// The last op of region `r`'s first block, and that block's argument count
pub(super) fn body<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, r: usize) -> Option<(Option<mlircontext::OpId>, usize)> {
    let b = *ssa.blocks(*ssa.regions(op).get(r)?).first()?;
    Some((ssa.last_op(b), ssa.args(b).len()))
}

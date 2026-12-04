#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.launder.invariant.group", format = "$ptr attr-dict `:` qualified(type($ptr))", results(res), traits(SameOperandsAndResultType))]
pub struct LaunderInvariantGroupOp<'a> {
    #[slot(res)]
    pub ptr: ValueId,
    pub res: Type<'a>,
}

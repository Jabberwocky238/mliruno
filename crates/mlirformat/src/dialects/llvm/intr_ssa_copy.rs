#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.ssa.copy", format = "$operand attr-dict `:` type($operand)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct SSACopyOp<'a> {
    #[slot(res)]
    pub operand: ValueId,
    pub res: Type<'a>,
}

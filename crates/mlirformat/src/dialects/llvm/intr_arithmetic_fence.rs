#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.arithmetic.fence", format = "`(` $in `)` attr-dict `:` functional-type($in, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct ArithmeticFenceOp<'a> {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    pub res: Type<'a>,
}

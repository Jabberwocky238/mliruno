#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.expect", format = "$val `,` $expected attr-dict `:` type($val)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct ExpectOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    pub res: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.expect.with.probability", format = "$val `,` $expected `,` $prob attr-dict `:` type($val)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ExpectWithProbabilityOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    #[attr(int = "f64")]
    pub prob: Attribute<'a>,
    pub res: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.fmuladd", format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")))]
pub struct FMulAddOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

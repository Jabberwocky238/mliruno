#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.ashr", format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("isExact" = C::Unit))]
pub struct AShrOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub res: Type<'a>,
}

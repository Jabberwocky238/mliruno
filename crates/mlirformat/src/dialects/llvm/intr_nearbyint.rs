#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.nearbyint", format = "`(` $in `)` attr-dict `:` functional-type($in, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")))]
pub struct NearbyintOp<'a> {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.vector.reduce.fminimum", format = "`(` $in `)` attr-dict `:` functional-type($in, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")), kinds(operands = [K::Vector]))]
pub struct vector_reduce_fminimum<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}

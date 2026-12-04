#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vector.reduce.fadd", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")), kinds(operands = [K::Float, K::Vector]))]
pub struct vector_reduce_fadd<'a> {
    #[slot(start_value_ty)]
    pub start_value: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub start_value_ty: Type<'a>,
    pub input_ty: Type<'a>,
    pub res: Type<'a>,
}

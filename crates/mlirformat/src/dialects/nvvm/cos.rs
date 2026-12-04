#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cos`: Cosine (fast approximation)
///
/// Computes a fast approximation of the cosine of the input value (in
/// radians). The `ftz` attribute, when set, flushes subnormal inputs
/// and results to sign-preserving zero.
#[mlir::op("nvvm.cos", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool), kinds(operands = [K::Float], results = [K::Float]))]
pub struct CosOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

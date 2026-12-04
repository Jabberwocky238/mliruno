#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.ex2`: Base-2 exponential (fast approximation)
///
/// Computes a fast approximation of 2 raised to the power of the input
/// value. The `ftz` attribute, when set, flushes subnormal inputs and
/// results to sign-preserving zero.
#[mlir::op("nvvm.ex2", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool), kinds(operands = [K::Float], results = [K::Float]))]
pub struct Ex2Op<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

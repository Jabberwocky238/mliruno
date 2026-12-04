#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.log2`: Base-2 logarithm (fast approximation)
///
/// Computes a fast approximation of the base-2 logarithm of the input
/// value. The `ftz` attribute, when set, flushes subnormal inputs and
/// results to sign-preserving zero.
#[mlir::op("nvvm.log2", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool), kinds(operands = [K::Float], results = [K::Float]))]
pub struct Log2Op<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

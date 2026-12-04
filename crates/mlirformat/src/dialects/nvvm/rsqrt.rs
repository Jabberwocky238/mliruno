#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.rsqrt`: Reciprocal square root (fast approximation)
///
/// Computes an approximation of the reciprocal of the square root of the
/// input value: `d = 1 / sqrt(a)`. Supports both f32 and f64. The maximum
/// relative error for the f32 form over the entire positive finite range
/// is 2^-22.9.
///
/// The `ftz` attribute, when set, flushes subnormal inputs and results to
/// sign-preserving zero. For f64 inputs, `ftz=true` selects a coarser
/// approximation that uses only the upper 32 bits of the input (the lower
/// 32 bits of the result are zeroed).
///
/// For more information, see PTX ISA:
/// [rsqrt](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-rsqrt)
#[mlir::op("nvvm.rsqrt", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool))]
pub struct RsqrtOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

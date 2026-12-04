#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.sin`: Sine (fast approximation)
///
/// Computes a fast approximation of the sine of the input value (in radians).
/// The `ftz` attribute, when set, flushes subnormal inputs and results to
/// sign-preserving zero.
///
/// For more information, see PTX ISA:
/// [sin](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sin)
#[mlir::op("nvvm.sin", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool), kinds(operands = [K::Float], results = [K::Float]))]
pub struct SinOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

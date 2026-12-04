#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.sqrt.approx`: Square root (fast approximation)
///
/// Computes a fast approximation of the square root of the input value
/// (`res = sqrt(src)`). The maximum relative error over the entire positive
/// finite range is 2^-23.
///
/// The `ftz` attribute, when set, flushes subnormal inputs and results to
/// sign-preserving zero.
///
/// For more information, see PTX ISA:
/// [sqrt](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sqrt)
#[mlir::op("nvvm.sqrt.approx", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("ftz" = C::Bool), kinds(operands = [K::Float], results = [K::Float]))]
pub struct SqrtApproxOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

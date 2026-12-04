#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.fma`: Performs floating point fused multiply-add operation with support for mixed      precision operands
///
/// The `nvvm.fma` operation performs floating point fused multiply-add of
/// three operands of the same type.
///
/// The rounding mode is specified by the `rnd` attribute, saturation mode by
/// the `sat` attribute, flush-to-zero by the `ftz` attribute, and ReLU by the
/// `relu` attribute.
///
/// Out-of-bounds (OOB) behavior is controlled by the `oob` attribute. `oob`
/// clamps the result to 0 if either of the operands is `OOB NaN` (see [Tensors](https://docs.nvidia.com/cuda/parallel-thread-execution/#tensors)).
///
/// For more information, see PTX ISA:
/// - [floating point fused multiply-add](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-fma)
/// - [half-precision floating point fused multiply-add](https://docs.nvidia.com/cuda/parallel-thread-execution/#half-precision-floating-point-instructions-fma)
#[mlir::op("nvvm.fma", format = "$a `,` $b `,` $c attr-dict `:` type($a)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rm", "rn", "rp", "rz"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "sat"])), "ftz" = C::Bool, "relu" = C::Bool, "oob" = C::Bool))]
pub struct FmaOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'a>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub oob: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

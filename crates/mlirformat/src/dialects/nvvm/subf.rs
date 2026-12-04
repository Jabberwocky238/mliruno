#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.subf`: Performs floating point subtraction of the given arguments `lhs` and `rhs`
///
/// The `nvvm.subf` operation performs floating point subtraction of two
/// operands.
///
/// It supports the same type combinations and modifiers as `nvvm.addf`.
/// This is equivalent to `nvvm.addf(lhs, -rhs)`.
///
/// For more information, see PTX ISA:
/// - [floating point subtraction](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sub)
/// - [half-precision floating point subtraction](https://docs.nvidia.com/cuda/parallel-thread-execution/#half-precision-floating-point-instructions-sub)
#[mlir::op("nvvm.subf", format = "$lhs `,` $rhs attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rm", "rn", "rp", "rz"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "sat"])), "ftz" = C::Bool))]
pub struct SubFOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

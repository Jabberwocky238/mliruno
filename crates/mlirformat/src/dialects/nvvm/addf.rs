use super::*;

/// Performs floating point addition of the given arguments `lhs` and `rhs`
#[mlir::op(
    "nvvm.addf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(BoolAttr(ftz), AnyTypeOf<(F16, BF16, F32, F64, VectorOfLengthAndType<2, (F16, BF16, F32, F64)>)>(lhs, rhs, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, AddSubF(rnd, sat, ftz, res))
)]
pub struct AddFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    pub res: Type<'static>,
}

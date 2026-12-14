use super::*;

/// Divide one value by another
#[mlir::op(
    "nvvm.divf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(BoolAttr(ftz, approx, full), AnyTypeOf<(F32, F64)>(lhs, rhs, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, DivF(rnd, ftz, approx, full, res))
)]
pub struct DivFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub approx: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub full: Option<Attribute<'static>>,
    pub res: Type<'static>,
}

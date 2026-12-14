use super::*;

/// Take the square root of a value
#[mlir::op(
    "nvvm.sqrt",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), AnyTypeOf<(F32, F64)>(src, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, Sqrt(rnd, ftz, res))
)]
pub struct SqrtOp {
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'static>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    pub res: Type<'static>,
}

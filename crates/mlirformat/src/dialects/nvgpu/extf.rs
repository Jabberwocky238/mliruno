use super::*;

/// Extend floating-point to wider floating-point
#[mlir::op(
    "nvgpu.extf",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Extf(in_, rnd, relu, out), AnyTypeOf<NVGPU_FloatLike>(in_), AnyTypeOf<NVGPU_FloatLike>(out))
)]
pub struct ExtfOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<rn>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub out: Type<'static>,
}

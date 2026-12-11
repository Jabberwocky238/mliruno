use super::*;

/// Truncate floating-point to narrower floating-point
#[mlir::op(
    "nvgpu.truncf",
    format = "$in (`,` $random_bits^)? attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct TruncfOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<RN>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<SATFINITE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[dtype(is = i32)]
    pub random_bits: Option<ValueId>,
    pub out: Type<'static>,
}

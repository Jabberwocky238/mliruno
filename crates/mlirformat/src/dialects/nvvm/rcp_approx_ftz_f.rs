use super::*;

#[mlir::op(
    "nvvm.rcp.approx.ftz.f",
    format = "$arg attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct RcpApproxFtzF32Op {
    #[dtype(is = f32)]
    pub arg: ValueId,
    pub res: Type<'static>,
}

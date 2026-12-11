use super::*;

/// AMDGPU permlane swap op
#[mlir::op(
    "amdgpu.permlane_swap",
    format = "$src $row_length attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(result, src))
)]
pub struct PermlaneSwapOp {
    pub src: ValueId,
    #[attr(int = "i32")]
    pub row_length: Attribute<'static>,
    #[attr(default = "false")]
    pub fetch_inactive: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

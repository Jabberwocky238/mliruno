use super::*;

/// AMDGPU variable-selector permlane op (GFX12+)
#[mlir::op(
    "amdgpu.permlane_var",
    format = "$src `,` $selector attr-dict `:` type($result)",
    traits(BoolAttr(cross, fetch_inactive, bound_ctrl), AnyTypeOf<AnyIntegerOrFloatOr1DVector>(src), I32(selector), AnyTypeOf<AnyIntegerOrFloatOr1DVector>(result), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(result, src))
)]
pub struct PermlaneVarOp {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub selector: ValueId,
    #[attr(default = "false")]
    pub cross: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub fetch_inactive: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

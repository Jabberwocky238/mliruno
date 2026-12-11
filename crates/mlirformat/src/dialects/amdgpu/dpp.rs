use super::*;

/// AMDGPU DPP operation
#[mlir::op(
    "amdgpu.dpp",
    format = "$old $src $kind (`(` $permArgument^ `)`)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands, AllTypesMatch(result, old, src))
)]
pub struct DPPOp {
    pub old: ValueId,
    pub src: ValueId,
    #[attr(dialect = "amdgpu<dpp_perm")]
    pub kind: Attribute<'static>,
    #[name = "permArgument"]
    pub perm_argument: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0xf")]
    pub row_mask: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0xf")]
    pub bank_mask: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

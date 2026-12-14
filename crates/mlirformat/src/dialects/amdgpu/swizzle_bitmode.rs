use super::*;

/// AMDGPU ds_swizzle op, bitmode variant
#[mlir::op(
    "amdgpu.swizzle_bitmode",
    format = "$src $and_mask $or_mask $xor_mask attr-dict `:` type($result)",
    traits(I32Attr(and_mask, or_mask, xor_mask), AnyTypeOf<AnyIntegerOrFloatOr1DVector>(src, result), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(result, src))
)]
pub struct SwizzleBitModeOp {
    pub src: ValueId,
    #[attr(int = "i32")]
    pub and_mask: Attribute<'static>,
    #[attr(int = "i32")]
    pub or_mask: Attribute<'static>,
    #[attr(int = "i32")]
    pub xor_mask: Attribute<'static>,
    pub result: Type<'static>,
}

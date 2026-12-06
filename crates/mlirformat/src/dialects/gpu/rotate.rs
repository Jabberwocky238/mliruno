use super::*;

#[mlir::op(
    "gpu.rotate",
    format = "$value `,` $offset `,` $width attr-dict `:` type($value)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(value, rotate_result))
)]
pub struct RotateOp {
    pub value: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'static>,
    #[attr(int = "i32")]
    pub width: Attribute<'static>,
    #[name = "rotateResult"]
    #[dtype]
    pub rotate_result: Type<'static>,
    #[dtype(is = i1)]
    pub valid: Type<'static>,
}

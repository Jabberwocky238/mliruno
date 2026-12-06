use super::*;

#[mlir::op(
    "gpu.rotate",
    format = "$value `,` $offset `,` $width attr-dict `:` type($value)",
    results(
        rotate_result,
        valid
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct RotateOp {
    #[slot(rotate_result)]
    pub value: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'static>,
    #[attr(int = "i32")]
    pub width: Attribute<'static>,
    #[dtype(name = "rotateResult")]
    pub rotate_result: Type<'static>,
    #[dtype(is = i1)]
    pub valid: Type<'static>,
}

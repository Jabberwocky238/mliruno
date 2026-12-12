use super::*;

/// Creates a constant of type `shape.size`
#[mlir::op(
    "shape.const_size",
    format = "$value attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct ConstSizeOp {
    #[attr(int = "index")]
    pub value: Attribute<'static>,
    pub result: Type<'static>,
}

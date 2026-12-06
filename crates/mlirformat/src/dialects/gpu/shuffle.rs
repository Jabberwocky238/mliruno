use super::*;

#[mlir::op(
    "gpu.shuffle",
    format = "$mode $value `,` $offset `,` $width attr-dict `:` type($value)",
    results(
        shuffle_result,
        valid
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ShuffleOp {
    #[slot(shuffle_result)]
    pub value: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(width_ty)]
    pub width: ValueId,
    #[attr(dialect = "gpu<shuffle_mode")]
    pub mode: Attribute<'static>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'static>,
    #[dtype(is = i32)]
    pub width_ty: Type<'static>,
    #[dtype(name = "shuffleResult")]
    pub shuffle_result: Type<'static>,
    #[dtype(is = i1)]
    pub valid: Type<'static>,
}

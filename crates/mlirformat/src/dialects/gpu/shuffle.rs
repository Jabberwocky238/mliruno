use super::*;

#[mlir::op(
    "gpu.shuffle",
    format = "$mode $value `,` $offset `,` $width attr-dict `:` type($value)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(value, shuffle_result))
)]
pub struct ShuffleOp {
    pub value: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub width: ValueId,
    #[attr(dialect = "gpu<shuffle_mode")]
    pub mode: Attribute<'static>,
    #[name = "shuffleResult"]
    #[dtype]
    pub shuffle_result: Type<'static>,
    #[dtype(is = i1)]
    pub valid: Type<'static>,
}

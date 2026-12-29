use super::*;

#[mlir::op(
    "gpu.shuffle",
    format = "$mode $value `,` $offset `,` $width attr-dict `:` type($value)",
    traits(Pure, AllTypesMatch(value, shuffle_result))
)]
pub struct ShuffleOp {
    pub value: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub width: ValueId,
    pub mode: ShuffleMode,
    #[name = "shuffleResult"]
    pub shuffle_result: Ty,
    #[dtype(is = i1)]
    pub valid: Ty,
}

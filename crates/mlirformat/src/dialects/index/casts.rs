use super::*;

/// index 与定宽整数互转：变宽时符号扩展或截断
#[mlir::op(
    "index.casts",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CastSOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}

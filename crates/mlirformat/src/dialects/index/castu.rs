use super::*;

/// index 与定宽整数互转：变宽时零扩展或截断
#[mlir::op(
    "index.castu",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<(AnyInteger, Index)>(input, output), IndexCastPair(input, output))
)]
pub struct CastUOp {
    pub input: ValueId,
    pub output: Type<'static>,
}

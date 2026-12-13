use super::*;

#[mlir::op(
    "sparse_tensor.lvl",
    format = "attr-dict $source `,` $index `:` type($source)",
)]
pub struct LvlOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

use super::*;

#[mlir::op(
    "sparse_tensor.lvl",
    format = "attr-dict $source `,` $index `:` type($source)",
    traits(AnySparseTensor(source), Index(index, result)),
    verify(Lvl(source, index))
)]
pub struct LvlOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}

use super::*;

#[mlir::op(
    "sparse_tensor.load",
    format = "$tensor (`hasInserts` $hasInserts^)? attr-dict `:` type($tensor)",
    traits(AnySparseTensor(tensor), AnyTensor(result), SameOperandsAndResultType)
)]
pub struct LoadOp {
    pub tensor: ValueId,
    #[name = "hasInserts"]
    pub has_inserts: bool,
    #[dtype(eq = tensor)]
    pub result: Type<'static>,
}

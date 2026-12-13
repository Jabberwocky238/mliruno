use super::*;

#[mlir::op(
    "sparse_tensor.compress",
    format = "$values `,` $filled `,` $added `,` $count `into` $tensor `[` $lvlCoords `]` attr-dict `:` type($values) `,` type($filled) `,` type($added) `,` type($tensor)",
)]
pub struct CompressOp {
    pub values: ValueId,
    pub filled: ValueId,
    pub added: ValueId,
    #[dtype(is = index)]
    pub count: ValueId,
    pub tensor: ValueId,
    #[name = "lvlCoords"]
    #[dtype(is = index)]
    pub lvl_coords: Vec<ValueId>,
    #[dtype(eq = tensor)]
    pub result: Type<'static>,
}

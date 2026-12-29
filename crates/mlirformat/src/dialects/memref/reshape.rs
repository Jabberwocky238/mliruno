use super::*;

#[mlir::op(
    "memref.reshape",
    asm_name = "reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    traits(Pure, MemrefReshape(source, shape, result))
)]
pub struct ReshapeOp {
    pub source: ValueId,
    pub shape: ValueId,
    pub result: Ty,
}

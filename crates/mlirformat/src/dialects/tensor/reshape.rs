use super::*;

#[mlir::op(
    "tensor.reshape",
    asm_name = "reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Reshape(source, shape, result))
)]
pub struct ReshapeOp {
    pub source: ValueId,
    pub shape: ValueId,
    pub result: Type<'static>,
}

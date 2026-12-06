use super::*;

#[mlir::op(
    "tensor.reshape",
    asm_name = "reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ReshapeOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'static>,
    pub shape_ty: Type<'static>,
    pub result: Type<'static>,
}

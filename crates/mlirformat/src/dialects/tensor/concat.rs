use super::*;

#[mlir::op(
    "tensor.concat",
    asm_name = "concat",
    format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ConcatOp {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attribute<'static>,
    pub inputs_ty: Vec<Type<'static>>,
    pub result: Type<'static>,
}

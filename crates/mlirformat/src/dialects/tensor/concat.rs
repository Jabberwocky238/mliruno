use super::*;

#[mlir::op(
    "tensor.concat",
    asm_name = "concat",
    format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Concat(inputs, dim, result))
)]
pub struct ConcatOp {
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attribute<'static>,
    pub result: Type<'static>,
}

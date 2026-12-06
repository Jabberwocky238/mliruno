use super::*;

#[mlir::op(
    "tensor.insert",
    asm_name = "inserted",
    format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct InsertOp {
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = result)]
    pub scalar_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}

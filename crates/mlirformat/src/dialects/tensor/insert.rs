use super::*;

#[mlir::op(
    "tensor.insert",
    asm_name = "inserted",
    format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest, result), InsertIndices(dest, indices))
)]
pub struct InsertOp {
    #[dtype(el = result)]
    pub scalar: ValueId,
    pub dest: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub result: Type<'static>,
}

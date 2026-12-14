use super::*;

#[mlir::op(
    "cf.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, AnyType(dest_operands), SuccessorOperands(dest, dest_operands))
)]
pub struct Br {
    pub dest: BlockId,
    #[name = "destOperands"]
    pub dest_operands: Vec<ValueId>,
}

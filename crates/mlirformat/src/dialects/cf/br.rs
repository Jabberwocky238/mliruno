use super::*;

#[mlir::op(
    "cf.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct Br {
    #[successor]
    pub dest: BlockId,
    #[name = "destOperands"]
    pub dest_operands: Vec<ValueId>,
}

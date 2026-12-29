use super::*;

#[mlir::op(
    "cf.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(Pure, IsTerminator, AnyType(dest_operands)),
    verify(SuccessorOperands(dest, dest_operands))
)]
pub struct Br {
    pub dest: BlockId,
    #[name = "destOperands"]
    pub dest_operands: Vec<ValueId>,
}

use super::*;

#[mlir::op(
    "cf.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct Br {
    #[successor]
    pub dest: BlockId,
    #[slot(dest_types, name = "destOperands")]
    pub dest_operands: Vec<ValueId>,
    pub dest_types: Vec<Type<'static>>,
}

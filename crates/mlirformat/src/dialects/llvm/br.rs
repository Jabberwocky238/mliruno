use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(Pure, IsTerminator, LLVM_Type(dest_operands))
)]
pub struct BrOp {
    #[name = "destOperands"]
    pub dest_operands: Vec<ValueId>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attr>,
    pub dest: BlockId,
}

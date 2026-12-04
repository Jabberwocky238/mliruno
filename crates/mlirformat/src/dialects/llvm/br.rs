#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.br", format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct BrOp<'a> {
    #[slot(dest_operands_ty, name = "destOperands")]
    pub dest_operands: Vec<ValueId>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'a>>,
    #[successor]
    pub dest: BlockId,
    pub dest_operands_ty: Vec<Type<'a>>,
}

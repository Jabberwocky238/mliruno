#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.cond_br", format = "$condition ( `weights` `(` $branch_weights^ `)` )? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict", traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects(), ods("branch_weights" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct CondBrOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(true_dest_operands_ty, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[slot(false_dest_operands_ty, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'a>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub true_dest_operands_ty: Vec<Type<'a>>,
    pub false_dest_operands_ty: Vec<Type<'a>>,
}

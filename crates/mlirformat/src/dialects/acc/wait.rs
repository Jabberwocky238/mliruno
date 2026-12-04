#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.wait`: wait operation
///
/// The "acc.wait" operation represents the OpenACC wait executable
/// directive.
///
/// Example:
///
/// ```mlir
/// acc.wait(%value1: index)
/// acc.wait() async(%async1: i32)
/// ```
///
/// acc.wait does not implement MemoryEffects interface,
/// so it affects all the resources. This is conservatively
/// correct. More precise modelling of the memory effects
/// seems to be impossible without the whole program analysis.
#[mlir::op("acc.wait", format = "( `(` $waitOperands^ `:` type($waitOperands) `)` )? oilist( `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $async) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `if` `(` $ifCond `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments), ods("async" = C::Unit))]
pub struct WaitOp<'a> {
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[attr(name = "async")]
    pub async_: bool,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

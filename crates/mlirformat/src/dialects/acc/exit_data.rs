#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.exit_data`: exit data operation
///
/// The "acc.exit_data" operation represents the OpenACC exit data directive.
///
/// Example:
///
/// ```mlir
/// acc.exit_data delete(%d1 : memref<10xf32>) attributes {async}
/// ```
#[mlir::op("acc.exit_data", format = "oilist( `if` `(` $ifCond `)` | `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $async) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `wait` `` custom<OperandsWithKeywordOnly>($waitOperands, type($waitOperands), $wait) | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("async" = C::Unit, "wait" = C::Unit, "finalize" = C::Unit))]
pub struct ExitDataOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[attr(name = "async")]
    pub async_: bool,
    pub wait: bool,
    pub finalize: bool,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

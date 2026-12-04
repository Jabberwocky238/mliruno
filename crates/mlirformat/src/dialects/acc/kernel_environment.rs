#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.kernel_environment`: Decomposition of compute constructs to capture data mapping and asynchronous behavior information
///
/// The `acc.kernel_environment` operation represents a decomposition of
/// any OpenACC compute construct (acc.kernels, acc.parallel, or
/// acc.serial) that captures data mapping and asynchronous behavior:
/// - data clause operands
/// - async clause operands
/// - wait clause operands
///
/// This allows kernel execution parallelism and privatization to be
/// handled separately, facilitating eventual lowering to GPU dialect where
/// kernel launching and compute offloading are handled separately.
#[mlir::op("acc.kernel_environment", format = "oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $asyncOnly) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `wait` `` custom<OperandsWithKeywordOnly>($waitOperands, type($waitOperands), $waitOnly) ) $region attr-dict", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("asyncOnly" = C::Unit, "waitOnly" = C::Unit))]
pub struct KernelEnvironmentOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[attr(name = "asyncOnly")]
    pub async_only: bool,
    #[attr(name = "waitOnly")]
    pub wait_only: bool,
    pub region: RegionId,
    pub data_clause_operands_ty: Vec<Type<'a>>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.yield`: Yields the result computed in `spirv.SpecConstantOperation`'s     region back to the parent op.
///
/// This op is a special terminator whose only purpose is to terminate
/// an `spirv.SpecConstantOperation`'s enclosed region. It accepts a
/// single operand produced by the preceeding (and only other) instruction
/// in its parent block (see SPIRV_SpecConstantOperation for further
/// details). This op has no corresponding SPIR-V instruction.
///
/// #### Example:
///
/// ```mlir
/// %0 = ... (some op supported by SPIR-V OpSpecConstantOp)
/// spirv.mlir.yield %0
/// ```
#[mlir::op("spirv.mlir.yield", format = "attr-dict $operand `:` type($operand)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [SpecConstantOperationOp], IsTerminator), effects())]
pub struct YieldOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

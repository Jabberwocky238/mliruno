#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.reduce.return`: terminator for reduce operation
///
/// The `scf.reduce.return` operation is a special terminator operation for the block inside
/// `scf.reduce` regions. It terminates the region. It should have the same
/// operand type as the corresponding operand of the enclosing `scf.reduce` op.
///
/// Example:
///
/// ```mlir
/// scf.reduce.return %res : f32
/// ```
#[mlir::op("scf.reduce.return", format = "$result attr-dict `:` type($result)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [ReduceOp], IsTerminator), effects())]
pub struct ReduceReturnOp<'a> {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'a>,
}

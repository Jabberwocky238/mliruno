#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.logical_not`: Logical not operation
///
/// With the `emitc.logical_not` operation the logical operator ! (negation) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.logical_not %arg0 : i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// bool v2 = !v1;
/// ```
#[mlir::op("emitc.logical_not", format = "$operand attr-dict `:` qualified(type($operand))", results(result), kinds(results = [K::Integer]))]
pub struct LogicalNotOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

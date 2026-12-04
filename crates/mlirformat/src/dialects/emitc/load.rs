#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.load`: Load an lvalue into an SSA value.
///
/// This operation loads the content of a modifiable lvalue into an SSA value.
/// Modifications of the lvalue executed after the load are not observable on
/// the produced value.
///
/// Example:
///
/// ```mlir
/// %1 = emitc.load %0 : !emitc.lvalue<i32>
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v2 = v1;
/// ```
#[mlir::op("emitc.load", format = "$operand attr-dict `:` type($operand)", results(result), effects(read(operand = 0)))]
pub struct LoadOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(strip = "emitc.lvalue")]
    pub operand_ty: Type<'a>,
    #[dtype(el = operand_ty)]
    pub result: Type<'a>,
}

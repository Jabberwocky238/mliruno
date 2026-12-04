#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.conditional`: Conditional (ternary) operation
///
/// With the `emitc.conditional` operation the ternary conditional operator can
/// be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.cmp gt, %arg0, %arg1 : (i32, i32) -> i1
///
/// %c0 = "emitc.constant"() {value = 10 : i32} : () -> i32
/// %c1 = "emitc.constant"() {value = 11 : i32} : () -> i32
///
/// %1 = emitc.conditional %0, %c0, %c1 : i32
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// bool v3 = v1 > v2;
/// int32_t v4 = 10;
/// int32_t v5 = 11;
/// int32_t v6 = v3 ? v4 : v5;
/// ```
#[mlir::op("emitc.conditional", format = "$condition `,` $true_value `,` $false_value attr-dict `:` type($result)", results(result), kinds(operands = [K::Integer, K::Any, K::Any]))]
pub struct ConditionalOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result)]
    pub true_value: ValueId,
    #[slot(result)]
    pub false_value: ValueId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub result: Type<'a>,
}

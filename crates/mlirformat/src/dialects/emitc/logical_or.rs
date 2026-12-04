#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.logical_or`: Logical or operation
///
/// With the `emitc.logical_or` operation the logical operator || (inclusive or)
/// can be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.logical_or %arg0, %arg1 : i32, i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// bool v3 = v1 || v2;
/// ```
#[mlir::op("emitc.logical_or", format = "$lhs `,` $rhs attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs))", results(result), kinds(results = [K::Integer]))]
pub struct LogicalOrOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

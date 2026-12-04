#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.cmp`: Comparison operation
///
/// With the `emitc.cmp` operation the comparison operators ==, !=, <, <=, >, >=, <=>
/// can be applied.
///
/// Its first argument is an attribute that defines the comparison operator:
///
/// - equal to (mnemonic: `"eq"`; integer value: `0`)
/// - not equal to (mnemonic: `"ne"`; integer value: `1`)
/// - less than (mnemonic: `"lt"`; integer value: `2`)
/// - less than or equal to (mnemonic: `"le"`; integer value: `3`)
/// - greater than (mnemonic: `"gt"`; integer value: `4`)
/// - greater than or equal to (mnemonic: `"ge"`; integer value: `5`)
/// - three-way-comparison (mnemonic: `"three_way"`; integer value: `6`)
///
/// Example:
/// ```mlir
/// // Custom form of the cmp operation.
/// %0 = emitc.cmp eq, %arg0, %arg1 : (i32, i32) -> i1
/// %1 = emitc.cmp lt, %arg2, %arg3 :
///     (
///       !emitc.opaque<"std::valarray<float>">,
///       !emitc.opaque<"std::valarray<float>">
///     ) -> !emitc.opaque<"std::valarray<bool>">
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// bool v5 = v1 == v2;
/// std::valarray<bool> v6 = v3 < v4;
/// ```
#[mlir::op("emitc.cmp", format = "$predicate `,` $lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)", results(result), ods("predicate" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6]) }))]
pub struct CmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: CmpPredicate,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

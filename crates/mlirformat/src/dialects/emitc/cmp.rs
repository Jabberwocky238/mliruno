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
#[mlir::op(
    "emitc.cmp",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)",
    results(result),
    ods("predicate" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6
        ])
    })
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cmp_accept_0 {
            input: r#"func.func @cmp(%arg0 : i32, %arg1 : f32, %arg2 : i64, %arg3 : f64, %arg4 : !emitc.opaque<"unsigned">, %arg5 : !emitc.opaque<"std::valarray<int>">, %arg6 : !emitc.opaque<"custom">) {
  %1 = emitc.cmp eq, %arg0, %arg2 : (i32, i64) -> i1
  %2 = emitc.cmp ne, %arg1, %arg3 : (f32, f64) -> i1
  %3 = emitc.cmp lt, %arg2, %arg4 : (i64, !emitc.opaque<"unsigned">) -> !emitc.opaque<"int">
  %4 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
  %5 = emitc.cmp gt, %arg6, %arg4 : (!emitc.opaque<"custom">, !emitc.opaque<"unsigned">) -> !emitc.opaque<"custom">
  %6 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
  %7 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
  
  return
}
"#,
            custom: r#"module {
  func.func @cmp(%arg0: i32, %arg1: f32, %arg2: i64, %arg3: f64, %arg4: !emitc.opaque<"unsigned">, %arg5: !emitc.opaque<"std::valarray<int>">, %arg6: !emitc.opaque<"custom">) {
    %0 = emitc.cmp eq, %arg0, %arg2 : (i32, i64) -> i1
    %1 = emitc.cmp ne, %arg1, %arg3 : (f32, f64) -> i1
    %2 = emitc.cmp lt, %arg2, %arg4 : (i64, !emitc.opaque<"unsigned">) -> !emitc.opaque<"int">
    %3 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
    %4 = emitc.cmp gt, %arg6, %arg4 : (!emitc.opaque<"custom">, !emitc.opaque<"unsigned">) -> !emitc.opaque<"custom">
    %5 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %6 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: i64, %arg3: f64, %arg4: !emitc.opaque<"unsigned">, %arg5: !emitc.opaque<"std::valarray<int>">, %arg6: !emitc.opaque<"custom">):
    %0 = "emitc.cmp"(%arg0, %arg2) <{predicate = 0 : i64}> : (i32, i64) -> i1
    %1 = "emitc.cmp"(%arg1, %arg3) <{predicate = 1 : i64}> : (f32, f64) -> i1
    %2 = "emitc.cmp"(%arg2, %arg4) <{predicate = 2 : i64}> : (i64, !emitc.opaque<"unsigned">) -> !emitc.opaque<"int">
    %3 = "emitc.cmp"(%arg3, %arg3) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %4 = "emitc.cmp"(%arg6, %arg4) <{predicate = 4 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"unsigned">) -> !emitc.opaque<"custom">
    %5 = "emitc.cmp"(%arg5, %arg5) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %6 = "emitc.cmp"(%arg6, %arg6) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

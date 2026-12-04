#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.array.broadcast`: construct an array with the given value stored at every index
///
/// This operation represents a broadcast of the 'value' operand to all indices
/// of the array. It is equivalent to
/// ```text
/// %0 = smt.declare_fun "array" : !smt.array<[!smt.int -> !smt.bool]>
/// %1 = smt.forall ["idx"] {
/// ^bb0(%idx: !smt.int):
///   %2 = smt.array.select %0[%idx] : !smt.array<[!smt.int -> !smt.bool]>
///   %3 = smt.eq %value, %2 : !smt.bool
///   smt.yield %3 : !smt.bool
/// }
/// smt.assert %1
/// // return %0
/// ```
///
/// In SMT-LIB, this is frequently written as
/// `((as const (Array Int Bool)) value)`.
#[mlir::op(
    "smt.array.broadcast",
    format = "$value attr-dict `:` qualified(type($result))",
    results(result),
    types("result" = Tp::Dialect("smt.array"))
)]
pub struct ArrayBroadcastOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(el = result)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "smt.array")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept array_broadcast_accept_0 {
            input: r#"smt.solver () : () -> () {
  %c = smt.int.constant 0
  %true = smt.constant true


  %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
  %1 = smt.array.store %0[%c], %true : !smt.array<[!smt.int -> !smt.bool]>
  %2 = smt.array.select %1[%c] : !smt.array<[!smt.int -> !smt.bool]>
  smt.assert %2

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0 = smt.int.constant 0
    %true = smt.constant true
    %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
    %1 = smt.array.store %0[%c0], %true : !smt.array<[!smt.int -> !smt.bool]>
    %2 = smt.array.select %1[%c0] : !smt.array<[!smt.int -> !smt.bool]>
    smt.assert %2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.array.broadcast"(%1) : (!smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %3 = "smt.array.store"(%2, %0, %1) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int, !smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %4 = "smt.array.select"(%3, %0) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept array_broadcast_accept_1 {
            input: r#"func.func @arrayOperations(%arg0: !smt.bool) {
  %0 = smt.array.broadcast %arg0 {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>
  %1 = smt.array.select %0[%arg0] {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>
  %2 = smt.array.store %0[%arg0], %arg0 {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>

  return
}
"#,
            custom: r#"module {
  func.func @arrayOperations(%arg0: !smt.bool) {
    %0 = smt.array.broadcast %arg0 {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>
    %1 = smt.array.select %0[%arg0] {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>
    %2 = smt.array.store %0[%arg0], %arg0 {smt.some_attr} : !smt.array<[!smt.bool -> !smt.bool]>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!smt.bool) -> (), sym_name = "arrayOperations"}> ({
  ^bb0(%arg0: !smt.bool):
    %0 = "smt.array.broadcast"(%arg0) {smt.some_attr} : (!smt.bool) -> !smt.array<[!smt.bool -> !smt.bool]>
    %1 = "smt.array.select"(%0, %arg0) {smt.some_attr} : (!smt.array<[!smt.bool -> !smt.bool]>, !smt.bool) -> !smt.bool
    %2 = "smt.array.store"(%0, %arg0, %arg0) {smt.some_attr} : (!smt.array<[!smt.bool -> !smt.bool]>, !smt.bool, !smt.bool) -> !smt.array<[!smt.bool -> !smt.bool]>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

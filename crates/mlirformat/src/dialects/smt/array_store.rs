#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.array.store`: stores a value at a given index and returns the new array
///
/// This operation returns a new array which is the same as the 'array' operand
/// except that the value at the given 'index' is changed to the given 'value'.
/// The semantics are equivalent to the 'store' operator described in the
/// [SMT ArrayEx theory](https://smtlib.cs.uiowa.edu/Theories/ArraysEx.smt2) of
/// the SMT-LIB standard 2.7.
#[mlir::op(
    "smt.array.store",
    format = "$array `[` $index `]` `,` $value attr-dict `:` qualified(type($array))",
    results(result),
    types(
        "array" = Tp::Dialect("smt.array"),
        "result" = Tp::Dialect("smt.array")
    ),
    matches("all of {array, result} have same type" = Same(
        What::Type,
        &[
            "array",
            "result"
        ]
    ))
)]
pub struct ArrayStoreOp<'a> {
    #[slot(result)]
    pub array: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(domain = result)]
    pub index_ty: Type<'a>,
    #[dtype(el = result)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "smt.array")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept array_store_accept_0 {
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
        accept array_store_accept_1 {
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

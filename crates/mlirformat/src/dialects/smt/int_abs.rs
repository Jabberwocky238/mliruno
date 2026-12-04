#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.abs`: the absolute value of an Int
///
/// This operation represents the absolute value function for the `Int` sort.
/// The semantics are equivalent to the `abs` operator as described in the
/// [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op(
    "smt.int.abs",
    format = "$input attr-dict",
    results(result),
    types(
        "input" = Tp::Dialect("smt.int"),
        "result" = Tp::Dialect("smt.int")
    )
)]
pub struct IntAbsOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.int")]
    pub input_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept int_abs_accept_0 {
            input: r#"func.func @integer_operations() {
  %0 = smt.int.constant -123 {smt.some_attr}
  %1 = smt.int.constant 184467440737095516152 {smt.some_attr}


  %2 = smt.int.add %0, %0, %0 {smt.some_attr}
  %3 = smt.int.mul %0, %0, %0 {smt.some_attr}
  %4 = smt.int.sub %0, %0 {smt.some_attr}
  %5 = smt.int.div %0, %0 {smt.some_attr}
  %6 = smt.int.mod %0, %0 {smt.some_attr}
  %7 = smt.int.abs %0 {smt.some_attr}

  %9 = smt.int.cmp le %0, %0 {smt.some_attr}
  %10 = smt.int.cmp lt %0, %0 {smt.some_attr}
  %11 = smt.int.cmp ge %0, %0 {smt.some_attr}
  %12 = smt.int.cmp gt %0, %0 {smt.some_attr}
  %13 = smt.int2bv %0 {smt.some_attr} : !smt.bv<4>

  return
}
"#,
            custom: r#"module {
  func.func @integer_operations() {
    %c-123 = smt.int.constant -123 {smt.some_attr}
    %c184467440737095516152 = smt.int.constant 184467440737095516152 {smt.some_attr}
    %0 = smt.int.add %c-123, %c-123, %c-123 {smt.some_attr}
    %1 = smt.int.mul %c-123, %c-123, %c-123 {smt.some_attr}
    %2 = smt.int.sub %c-123, %c-123 {smt.some_attr}
    %3 = smt.int.div %c-123, %c-123 {smt.some_attr}
    %4 = smt.int.mod %c-123, %c-123 {smt.some_attr}
    %5 = smt.int.abs %c-123 {smt.some_attr}
    %6 = smt.int.cmp le %c-123, %c-123 {smt.some_attr}
    %7 = smt.int.cmp lt %c-123, %c-123 {smt.some_attr}
    %8 = smt.int.cmp ge %c-123, %c-123 {smt.some_attr}
    %9 = smt.int.cmp gt %c-123, %c-123 {smt.some_attr}
    %10 = smt.int2bv %c-123 {smt.some_attr} : !smt.bv<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "integer_operations"}> ({
    %0 = "smt.int.constant"() <{value = 3973 : ui12}> {smt.some_attr} : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 184467440737095516152 : ui84}> {smt.some_attr} : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) {smt.some_attr} : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.int.mul"(%0, %0, %0) {smt.some_attr} : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %4 = "smt.int.sub"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %5 = "smt.int.div"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %6 = "smt.int.mod"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.int.abs"(%0) {smt.some_attr} : (!smt.int) -> !smt.int
    %8 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %9 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %10 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %11 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %12 = "smt.int2bv"(%0) {smt.some_attr} : (!smt.int) -> !smt.bv<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.mul`: integer multiplication
///
/// This operation represents (infinite-precision) integer multiplication.
/// The semantics are equivalent to the corresponding operator described in
/// the [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op(
    "smt.int.mul",
    format = "$inputs attr-dict",
    results(result),
    types(
        "inputs" = Tp::Dialect("smt.int"),
        "result" = Tp::Dialect("smt.int")
    )
)]
pub struct IntMulOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!smt.int")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept int_mul_accept_0 {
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
        accept int_mul_accept_1 {
            input: r#"smt.solver () : () -> () {
  %0 = smt.int.constant 5
  %1 = smt.int.constant 10


  %2 = smt.int.add %0, %0, %0
  %a2 = smt.eq %2, %1 : !smt.int
  smt.assert %a2


  %3 = smt.int.mul %0, %0, %0
  %a3 = smt.eq %3, %1 : !smt.int
  smt.assert %a3


  %4 = smt.int.sub %0, %0
  %a4 = smt.eq %4, %1 : !smt.int
  smt.assert %a4


  %5 = smt.int.div %0, %0
  %a5 = smt.eq %5, %1 : !smt.int
  smt.assert %a5


  %6 = smt.int.mod %0, %0
  %a6 = smt.eq %6, %1 : !smt.int
  smt.assert %a6


  %9 = smt.int.cmp le %0, %0
  smt.assert %9


  %10 = smt.int.cmp lt %0, %0
  smt.assert %10


  %11 = smt.int.cmp ge %0, %0
  smt.assert %11


  %12 = smt.int.cmp gt %0, %0
  smt.assert %12

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c5 = smt.int.constant 5
    %c10 = smt.int.constant 10
    %0 = smt.int.add %c5, %c5, %c5
    %1 = smt.eq %0, %c10 : !smt.int
    smt.assert %1
    %2 = smt.int.mul %c5, %c5, %c5
    %3 = smt.eq %2, %c10 : !smt.int
    smt.assert %3
    %4 = smt.int.sub %c5, %c5
    %5 = smt.eq %4, %c10 : !smt.int
    smt.assert %5
    %6 = smt.int.div %c5, %c5
    %7 = smt.eq %6, %c10 : !smt.int
    smt.assert %7
    %8 = smt.int.mod %c5, %c5
    %9 = smt.eq %8, %c10 : !smt.int
    smt.assert %9
    %10 = smt.int.cmp le %c5, %c5
    smt.assert %10
    %11 = smt.int.cmp lt %c5, %c5
    smt.assert %11
    %12 = smt.int.cmp ge %c5, %c5
    smt.assert %12
    %13 = smt.int.cmp gt %c5, %c5
    smt.assert %13
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept int_mul_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "integer_operations"}> ({
    %0 = "smt.int.constant"() <{value = 3973 : ui12}> {smt.some_attr} : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 184467440737095516152 : ui84}> {smt.some_attr} : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) {smt.some_attr} : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.int.mul"() {smt.some_attr} : () -> !smt.int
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
            custom: r#"module {
  func.func @integer_operations() {
    %c-123 = smt.int.constant -123 {smt.some_attr}
    %c184467440737095516152 = smt.int.constant 184467440737095516152 {smt.some_attr}
    %0 = smt.int.add %c-123, %c-123, %c-123 {smt.some_attr}
    %1 = smt.int.mul  {smt.some_attr}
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
    %3 = "smt.int.mul"() {smt.some_attr} : () -> !smt.int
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

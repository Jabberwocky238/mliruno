#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int2bv`: Convert an integer to an inferred-width bitvector.
///
/// Designed to lower directly to an operation of the same name in Z3. The Z3
/// C API describes the semantics as follows:
/// Create an n bit bit-vector from the integer argument t1.
/// The resulting bit-vector has n bits, where the i'th bit (counting from 0
/// to n-1) is 1 if (t1 div 2^i) mod 2 is 1.
/// The node t1 must have integer sort.
#[mlir::op(
    "smt.int2bv",
    format = "$input attr-dict `:` qualified(type($result))",
    results(result),
    types(
        "input" = Tp::Dialect("smt.int"),
        "result" = Tp::Dialect("smt.bv")
    )
)]
pub struct Int2BVOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.int")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept int2bv_accept_0 {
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

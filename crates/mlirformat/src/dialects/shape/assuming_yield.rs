#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.assuming_yield`: Yield operation
///
/// This yield operation represents a return operation within the
/// `shape.assuming` operation region. The operation takes variable number of
/// operands and produces no results. The operand number and types must match
/// the number and types of parent `shape.assuming` results.
#[mlir::op(
    "shape.assuming_yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::shape::AssumingOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct AssumingYieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assuming_yield_upstream {
            input: r#"func.func @test_constraints() {
  %0 = shape.const_shape [] : !shape.shape
  %1 = shape.const_shape [1, 2, 3] : !shape.shape
  %true = arith.constant true
  %w0 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
  %w1 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
  %w2 = shape.const_witness true
  %w3 = shape.const_witness false
  %w4 = shape.cstr_require %true, "msg"
  %w_all = shape.assuming_all %w0, %w1, %w2, %w3, %w4
  shape.assuming %w_all -> !shape.shape {
    %2 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
    shape.assuming_yield %2 : !shape.shape
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_constraints() {
    %0 = shape.const_shape [] : !shape.shape
    %1 = shape.const_shape [1, 2, 3] : !shape.shape
    %true = arith.constant true
    %2 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
    %3 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
    %4 = shape.const_witness true
    %5 = shape.const_witness false
    %6 = shape.cstr_require %true, "msg"
    %7 = shape.assuming_all %2, %3, %4, %5, %6
    %8 = shape.assuming %7 -> (!shape.shape) {
      %9 = shape.any %0, %1 : !shape.shape, !shape.shape -> !shape.shape
      shape.assuming_yield %9 : !shape.shape
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %0 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %2 = "arith.constant"() <{value = true}> : () -> i1
    %3 = "shape.cstr_broadcastable"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %4 = "shape.cstr_eq"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %5 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %6 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %7 = "shape.cstr_require"(%2) <{msg = "msg"}> : (i1) -> !shape.witness
    %8 = "shape.assuming_all"(%3, %4, %5, %6, %7) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %9 = "shape.assuming"(%8) ({
      %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%10) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify assuming_yield_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %0 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %2 = "arith.constant"() <{value = true}> : () -> i1
    %3 = "shape.cstr_broadcastable"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %4 = "shape.cstr_eq"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %5 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %6 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %7 = "shape.cstr_require"(%2) <{msg = "msg"}> : (i1) -> !shape.witness
    %8 = "shape.assuming_all"(%3, %4, %5, %6, %7) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %9 = "shape.assuming"(%8) ({
      %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"() : () -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.assuming' op along control flow edge from Operation shape.assuming_yield to Operation shape.assuming: region branch point has 0 operands, but region successor needs 1 inputs"#,
        }
    }
}

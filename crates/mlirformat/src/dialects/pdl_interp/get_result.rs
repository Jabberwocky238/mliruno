#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_result`: Get a specified result from an `Operation`
///
/// `pdl_interp.get_result` operations try to get a specific result from an
/// operation. If the operation does not have a result for the given index, a
/// null value is returned.
///
/// Example:
///
/// ```mlir
/// %result = pdl_interp.get_result 1 of %op
/// ```
#[mlir::op(
    "pdl_interp.get_result",
    format = "$index `of` $inputOp attr-dict",
    results(value),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("index" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: Some(0),
        cases: None
    }),
    types(
        "inputOp" = Tp::Dialect("pdl.operation"),
        "value" = Tp::Dialect("pdl.value")
    )
)]
pub struct GetResultOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub value: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_result_accept_0 {
            input: r#"func.func @foreach(%ops: !pdl.range<operation>) {
  pdl_interp.foreach %op : !pdl.operation in %ops {
    %val = pdl_interp.get_result 0 of %op
    pdl_interp.continue
  } -> ^end

  ^end:
    pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @foreach(%arg0: !pdl.range<operation>) {
    pdl_interp.foreach %arg1 : !pdl.operation in %arg0 {
      %0 = pdl_interp.get_result 0 of %arg1
      pdl_interp.continue
    } -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<operation>) -> (), sym_name = "foreach"}> ({
  ^bb0(%arg0: !pdl.range<operation>):
    "pdl_interp.foreach"(%arg0)[^bb1] ({
    ^bb0(%arg1: !pdl.operation):
      %0 = "pdl_interp.get_result"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.continue"() : () -> ()
    }) : (!pdl.range<operation>) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

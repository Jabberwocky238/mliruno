#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.value_of`: Returns value of a !shape.value_shape operand
///
/// The operation takes !shape.value_shape, a.k.a. (value, shape) tuple as an
/// argument, and returns its value. The behavior is undefined for unknown and
/// invalid arguments.
#[mlir::op(
    "shape.value_of",
    format = "$arg attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Dialect("shape.value_shape"),
        "result" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ValueOfOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = "!shape.value_shape")]
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept value_of_upstream {
            input: r#"func.func @test_value_of(%arg0: !shape.value_shape) -> tensor<?xf32> {
  %0 = shape.value_of %arg0 : tensor<?xf32>
  return %0 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @test_value_of(%arg0: !shape.value_shape) -> tensor<?xf32> {
    %0 = shape.value_of %arg0 : tensor<?xf32>
    return %0 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.value_shape) -> tensor<?xf32>, sym_name = "test_value_of"}> ({
  ^bb0(%arg0: !shape.value_shape):
    %0 = "shape.value_of"(%arg0) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%0) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

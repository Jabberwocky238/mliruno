#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.with_shape`: Returns ValueShape with given shape
///
/// Returns ValueShape with the shape updated to match the shape operand. That
/// is a new ValueShape tuple is created with value equal to `operand`'s
/// value and shape equal to `shape`. If the ValueShape and given `shape` are
/// non-conformant, then the returned ValueShape will represent an error of
/// this mismatch. Similarly if either inputs are in an error state, then an
/// error is propagated.
///
/// Usage:
///   %0 = shape.with_shape %1, %2 : tensor<...>, !shape.shape
///
/// This is used, for example, where one combines shape function calculations
/// and/or call one shape function from another. E.g.,
///
/// ```mlir
/// func.func @shape_foobah(%a: !shape.value_shape,
///                    %b: !shape.value_shape,
///                    %c: !shape.value_shape) -> !shape.shape {
///   %0 = call @shape_foo(%a, %b) :
///     (!shape.value_shape, !shape.value_shape) -> !shape.shape
///   %1 = shape.with_shape %b, %0 : !shape.value_shape, !shape.shape
///   %2 = call @shape_bah(%c, %1) :
///     (!shape.value_shape, !shape.value_shape) -> !shape.shape
///   return %2 : !shape.shape
/// }
/// ```
///
/// This op need not be a refinement of the shape. In non-error cases the input
/// ValueShape's value and shape are conformant and so too for the output, but
/// the result may be less specified than `operand`'s shape as `shape` is
/// merely used to construct the new ValueShape. If join behavior is desired
/// then a join op should be used.
#[mlir::op(
    "shape.with_shape",
    format = "$operand `,` $shape attr-dict `:` type($operand) `,` type($shape)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
            Tp::And(&[
                Tp::Shaped,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::Dialect("shape.value_shape")
        ]),
        "shape" = Tp::Or(&[
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "result" = Tp::Dialect("shape.value_shape")
    )
)]
pub struct WithOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub operand_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    #[dtype(is = "!shape.value_shape")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept with_shape_accept_0 {
            input: r#"func.func @func1(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
  %1 = shape.shape_of %arg1 : !shape.value_shape -> !shape.shape
  %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
  return %2 : !shape.shape
}
func.func @func(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
  %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
  %2 = call @func1(%arg0, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
  return %2 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @func1(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.shape_of %arg1 : !shape.value_shape -> !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
  func.func @func(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
    %2 = call @func1(%arg0, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    return %2 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "func1"}> ({
  ^bb0(%arg2: !shape.value_shape, %arg3: !shape.value_shape):
    %3 = "shape.shape_of"(%arg2) : (!shape.value_shape) -> !shape.shape
    %4 = "shape.shape_of"(%arg3) : (!shape.value_shape) -> !shape.shape
    %5 = "shape.meet"(%3, %4) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%5) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "func"}> ({
  ^bb0(%arg0: !shape.value_shape, %arg1: !shape.value_shape):
    %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
    %1 = "shape.with_shape"(%arg1, %0) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %2 = "func.call"(%arg0, %1) <{callee = @func1}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

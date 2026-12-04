#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.dim`: Gets the specified extent from the shape of a shaped input
///
/// Gets the extent indexed by `dim` from the shape of the `value` operand. If
/// the index is error or out-of-bound then it returns an invalid size if the
/// return type carries error information else the behavior is undefined.
///
/// This is a convenience op that performs the equivalent of getting the extent
/// of a shape (e.g., `dim(x, i) == get_extent(shape_of(x), i)`).
#[mlir::op(
    "shape.dim",
    format = "$value `,` $index attr-dict `:` type($value) `,`type($index) `->` type($extent)",
    results(extent),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "index" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "extent" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ])
    )
)]
pub struct DimOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub value_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub extent: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dim_accept_0 {
            input: r#"func.func @dim(%arg : tensor<2x3xf32>, %idx : index) -> index {
  %result = shape.dim %arg, %idx : tensor<2x3xf32>, index -> index
  return %result : index
}
"#,
            custom: r#"module {
  func.func @dim(%arg0: tensor<2x3xf32>, %arg1: index) -> index {
    %0 = shape.dim %arg0, %arg1 : tensor<2x3xf32>, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xf32>, index) -> index, sym_name = "dim"}> ({
  ^bb0(%arg0: tensor<2x3xf32>, %arg1: index):
    %0 = "shape.dim"(%arg0, %arg1) : (tensor<2x3xf32>, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

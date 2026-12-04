#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.from_extent_tensor`: Creates a shape from a tensor of extents
///
/// Creates a shape from a 1D integral tensor of extents. The rank of the
/// resulting shape equals the number of elements in the tensor, and the
/// extents match the values of the elements.
#[mlir::op(
    "shape.from_extent_tensor",
    format = "$input attr-dict `:` type($input)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::Tensor]),
    types(
        "input" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Index)
        ]),
        "result" = Tp::Dialect("shape.shape")
    )
)]
pub struct FromExtentTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    #[dtype(is = "!shape.shape")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept from_extent_tensor_upstream {
            input: r#"func.func @test_from_extent_tensor(%arg: tensor<?xindex>) -> !shape.shape {
  %0 = shape.from_extent_tensor %arg : tensor<?xindex>
  return %0 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @test_from_extent_tensor(%arg0: tensor<?xindex>) -> !shape.shape {
    %0 = shape.from_extent_tensor %arg0 : tensor<?xindex>
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.from_extent_tensor"(%arg0) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.get_extent`: Gets the specified extent from a shape or extent tensor
///
/// Gets the extent indexed by `dim` from the `shape` operand. If the shape is
/// an error then it returns an invalid size.
#[mlir::op(
    "shape.get_extent",
    format = "$shape `,` $dim attr-dict `:` type($shape) `,` type($dim) `->` type($extent)",
    results(extent),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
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
        "dim" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "extent" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ])
    )
)]
pub struct GetExtentOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    #[slot(dim_ty)]
    pub dim: ValueId,
    pub shape_ty: Type<'a>,
    pub dim_ty: Type<'a>,
    pub extent: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_extent_accept_0 {
            input: r#"func.func @not_const(%arg0: tensor<?xindex>) -> index {
  %c3 = arith.constant 3 : index
  %0 = shape.get_extent %arg0, %c3 : tensor<?xindex>, index -> index
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @not_const(%arg0: tensor<?xindex>) -> index {
    %c3 = arith.constant 3 : index
    %0 = shape.get_extent %arg0, %c3 : tensor<?xindex>, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "not_const"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "arith.constant"() <{value = 3 : index}> : () -> index
    %1 = "shape.get_extent"(%arg0, %0) : (tensor<?xindex>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_extent_accept_1 {
            input: r#"func.func @not_const(%arg0 : !shape.shape) -> !shape.size {
  %c3 = shape.const_size 3
  %0 = shape.get_extent %arg0, %c3 : !shape.shape, !shape.size -> !shape.size
  return %0 : !shape.size
}
"#,
            custom: r#"module {
  func.func @not_const(%arg0: !shape.shape) -> !shape.size {
    %c3 = shape.const_size 3
    %0 = shape.get_extent %arg0, %c3 : !shape.shape, !shape.size -> !shape.size
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "not_const"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %1 = "shape.get_extent"(%arg0, %0) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%1) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_extent_accept_2 {
            input: r#"func.func @get_extent_from_extent_tensor(%extents : tensor<?xindex>, %idx : index)
    -> index {
  %result = shape.get_extent %extents, %idx : tensor<?xindex>, index -> index
  return %result : index
}
"#,
            custom: r#"module {
  func.func @get_extent_from_extent_tensor(%arg0: tensor<?xindex>, %arg1: index) -> index {
    %0 = shape.get_extent %arg0, %arg1 : tensor<?xindex>, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, index) -> index, sym_name = "get_extent_from_extent_tensor"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: index):
    %0 = "shape.get_extent"(%arg0, %arg1) : (tensor<?xindex>, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

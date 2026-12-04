#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.num_elements`: Returns the number of elements for a given shape
///
/// Returns the number of elements for a given shape which is the product of
/// its extents. If the argument is of type `shape` then the result will be of
/// type `size` and potential errors will be propagated. Otherwise, if the
/// argument is and extent tensor `tensor<?xindex>` then the result will be of
/// type `index`.
#[mlir::op(
    "shape.num_elements",
    format = "$shape attr-dict `:` type($shape) `->` type($result)",
    results(result),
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
        "result" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ])
    )
)]
pub struct NumElementsOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept num_elements_accept_0 {
            input: r#"func.func @num_elements_to_reduce_on_index(%shape : tensor<?xindex>) -> index {
  %num_elements = shape.num_elements %shape : tensor<?xindex> -> index
  return %num_elements : index
}
"#,
            custom: r#"module {
  func.func @num_elements_to_reduce_on_index(%arg0: tensor<?xindex>) -> index {
    %0 = shape.num_elements %arg0 : tensor<?xindex> -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "num_elements_to_reduce_on_index"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.num_elements"(%arg0) : (tensor<?xindex>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept num_elements_accept_1 {
            input: r#"func.func @num_elements_to_reduce(%shape : !shape.shape) -> !shape.size {
  %num_elements = shape.num_elements %shape : !shape.shape -> !shape.size
  return %num_elements : !shape.size
}
"#,
            custom: r#"module {
  func.func @num_elements_to_reduce(%arg0: !shape.shape) -> !shape.size {
    %0 = shape.num_elements %arg0 : !shape.shape -> !shape.size
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "num_elements_to_reduce"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.num_elements"(%arg0) : (!shape.shape) -> !shape.size
    "func.return"(%0) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept num_elements_accept_2 {
            input: r#"func.func @nonfoldable_num_elements(%shape : !shape.shape) -> !shape.size {
  %num_elements = shape.num_elements %shape : !shape.shape -> !shape.size
  return %num_elements : !shape.size
}
"#,
            custom: r#"module {
  func.func @nonfoldable_num_elements(%arg0: !shape.shape) -> !shape.size {
    %0 = shape.num_elements %arg0 : !shape.shape -> !shape.size
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "nonfoldable_num_elements"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.num_elements"(%arg0) : (!shape.shape) -> !shape.size
    "func.return"(%0) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

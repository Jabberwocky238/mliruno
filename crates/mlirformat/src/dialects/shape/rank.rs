#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.rank`: Gets the rank of a shape
///
/// Returns the rank of the shape or extent tensor, i.e. the number of extents.
#[mlir::op(
    "shape.rank",
    format = "$shape attr-dict `:` type($shape) `->` type($rank)",
    results(rank),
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
        "rank" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ])
    )
)]
pub struct RankOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub shape_ty: Type<'a>,
    pub rank: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rank_accept_0 {
            input: r#"func.func @rank(%shape : !shape.shape) {
  %rank = shape.rank %shape : !shape.shape -> !shape.size
  return
}
"#,
            custom: r#"module {
  func.func @rank(%arg0: !shape.shape) {
    %0 = shape.rank %arg0 : !shape.shape -> !shape.size
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> (), sym_name = "rank"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.rank"(%arg0) : (!shape.shape) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_1 {
            input: r#"func.func @rank(%shape : tensor<?xindex>) -> index {
  %rank = shape.rank %shape : tensor<?xindex> -> index
  return %rank : index
}
"#,
            custom: r#"module {
  func.func @rank(%arg0: tensor<?xindex>) -> index {
    %0 = shape.rank %arg0 : tensor<?xindex> -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "rank"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.rank"(%arg0) : (tensor<?xindex>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_2 {
            input: r#"func.func @dont_fold_rank(%shape : tensor<?xindex>) -> index {
  %rank = shape.rank %shape : tensor<?xindex> -> index
  return %rank : index
}
"#,
            custom: r#"module {
  func.func @dont_fold_rank(%arg0: tensor<?xindex>) -> index {
    %0 = shape.rank %arg0 : tensor<?xindex> -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "dont_fold_rank"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.rank"(%arg0) : (tensor<?xindex>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

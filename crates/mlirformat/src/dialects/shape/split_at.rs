#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.split_at`: Splits a shape at a given index
///
/// Splits a shape at a given dimension `index`, returning two shapes. If
/// `index` is negative, it is treated as indexing from the back of the shape.
/// This negative-handling behavior is important when handling unranked shapes,
/// where the positive index is not necessarily knowable due to a dynamic
/// number of leading dimensions. If the result is in extent tensor form out of
/// bounds indices result in undefined behavior.
///
/// Examples:
/// - split_at([4,5,6], index=0) -> [], [4,5,6]
/// - split_at([4,5,6], index=1) -> [4], [5,6]
/// - split_at([4,5,6], index=2) -> [4,5], [6]
/// - split_at([4,5,6], index=3) -> [4,5,6], []
/// - split_at([4,5,6], index=4) -> error
/// - split_at([4,5,6], index=-1) -> [4,5], [6]
/// - split_at([4,5,6], index=-2) -> [4], [5,6]
/// - split_at([4,5,6], index=-3) -> [], [4,5,6]
/// - split_at([4,5,6], index=-4) -> error
///
/// Requires:
/// - `index` is in the range [-rank(operand),rank(operand)]
///
/// Generic form only (no assembly format).
#[mlir::op(
    "shape.split_at",
    results(
        head,
        tail
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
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
        "index" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "head" = Tp::Or(&[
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
        "tail" = Tp::Or(&[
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
        ])
    )
)]
pub struct SplitAtOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub operand_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub head: Type<'a>,
    pub tail: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept split_at_accept_0 {
            input: r#"func.func @split_at(%shape: tensor<?xindex>, %index: index) -> (tensor<?xindex>, tensor<?xindex>) {
  %head, %tail = "shape.split_at"(%shape, %index) : (tensor<?xindex>, index) -> (tensor<?xindex>, tensor<?xindex>)
  return %head, %tail : tensor<?xindex>, tensor<?xindex>
}
"#,
            custom: r#"module {
  func.func @split_at(%arg0: tensor<?xindex>, %arg1: index) -> (tensor<?xindex>, tensor<?xindex>) {
    %head, %tail = "shape.split_at"(%arg0, %arg1) : (tensor<?xindex>, index) -> (tensor<?xindex>, tensor<?xindex>)
    return %head, %tail : tensor<?xindex>, tensor<?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, index) -> (tensor<?xindex>, tensor<?xindex>), sym_name = "split_at"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: index):
    %0:2 = "shape.split_at"(%arg0, %arg1) : (tensor<?xindex>, index) -> (tensor<?xindex>, tensor<?xindex>)
    "func.return"(%0#0, %0#1) : (tensor<?xindex>, tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept split_at_accept_1 {
            input: r#"func.func @f() -> (!shape.shape, !shape.shape) {
  %c5 = arith.constant 5 : index
  %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
  %head, %tail = "shape.split_at"(%0, %c5) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
  return %head, %tail : !shape.shape, !shape.shape
}
"#,
            custom: r#"module {
  func.func @f() -> (!shape.shape, !shape.shape) {
    %c5 = arith.constant 5 : index
    %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
    %head, %tail = "shape.split_at"(%0, %c5) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    return %head, %tail : !shape.shape, !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (!shape.shape, !shape.shape), sym_name = "f"}> ({
    %0 = "arith.constant"() <{value = 5 : index}> : () -> index
    %1 = "shape.const_shape"() <{shape = dense<[2, 3, 4, 5]> : tensor<4xindex>}> : () -> !shape.shape
    %2:2 = "shape.split_at"(%1, %0) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    "func.return"(%2#0, %2#1) : (!shape.shape, !shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept split_at_accept_2 {
            input: r#"func.func @f() -> (!shape.shape, !shape.shape) {
  %c2 = arith.constant 2 : index
  %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
  %head, %tail = "shape.split_at"(%0, %c2) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
  return %head, %tail : !shape.shape, !shape.shape

}
"#,
            custom: r#"module {
  func.func @f() -> (!shape.shape, !shape.shape) {
    %c2 = arith.constant 2 : index
    %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
    %head, %tail = "shape.split_at"(%0, %c2) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    return %head, %tail : !shape.shape, !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (!shape.shape, !shape.shape), sym_name = "f"}> ({
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "shape.const_shape"() <{shape = dense<[2, 3, 4, 5]> : tensor<4xindex>}> : () -> !shape.shape
    %2:2 = "shape.split_at"(%1, %0) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    "func.return"(%2#0, %2#1) : (!shape.shape, !shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

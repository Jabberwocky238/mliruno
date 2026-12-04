#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.div`: Division of sizes and indices
///
/// Divides two sizes or indices. If either operand is an error it will be
/// propagated to the result. The operands can be of type `size` or `index`.
/// If at least one of the operands can hold an error, i.e. if it is of type
/// `size`, the result must be of type `size`. If error propagation is not
/// possible because both operands are of type `index` then the result may be
/// of type  `size` or `index`. If both operands and result are of type
/// `index`, their runtime values could be negative. The result is rounded
/// toward negative infinity, i.e. floor(lhs / rhs), such that
///
/// ```text
/// div(lhs, rhs) * rhs + mod(lhs, rhs) = lhs
/// ```
///
/// always holds. If any of the values is of type `size`, the behavior for
/// negative value is undefined.
#[mlir::op(
    "shape.div",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "rhs" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ])
    )
)]
pub struct DivOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept div_accept_0 {
            input: r#"module {
  func.func @fold_div_index_neg_rhs() -> index {
    %c0 = arith.constant 0 : index
    %0 = shape.div %c0, %c0 : index, index -> index
    return %0 : index
  }
}
"#,
            custom: r#"module {
  func.func @fold_div_index_neg_rhs() -> index {
    %c0 = arith.constant 0 : index
    %0 = shape.div %c0, %c0 : index, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "fold_div_index_neg_rhs"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "shape.div"(%0, %0) : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept div_accept_1 {
            input: r#"func.func @fold_div_index() -> index {
  %c2 = arith.constant 10 : index
  %c3 = arith.constant 4 : index
  %result = shape.div %c2, %c3 : index, index -> index
  return %result : index
}
"#,
            custom: r#"module {
  func.func @fold_div_index() -> index {
    %c10 = arith.constant 10 : index
    %c4 = arith.constant 4 : index
    %0 = shape.div %c10, %c4 : index, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "fold_div_index"}> ({
    %0 = "arith.constant"() <{value = 10 : index}> : () -> index
    %1 = "arith.constant"() <{value = 4 : index}> : () -> index
    %2 = "shape.div"(%0, %1) : (index, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept div_accept_2 {
            input: r#"func.func @fold_div_index_neg_lhs() -> index {
  %c2 = arith.constant -10 : index
  %c3 = arith.constant 4 : index
  %result = shape.div %c2, %c3 : index, index -> index
  return %result : index
}
"#,
            custom: r#"module {
  func.func @fold_div_index_neg_lhs() -> index {
    %c-10 = arith.constant -10 : index
    %c4 = arith.constant 4 : index
    %0 = shape.div %c-10, %c4 : index, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "fold_div_index_neg_lhs"}> ({
    %0 = "arith.constant"() <{value = -10 : index}> : () -> index
    %1 = "arith.constant"() <{value = 4 : index}> : () -> index
    %2 = "shape.div"(%0, %1) : (index, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The shape ops of a custom form of MLIR's C++


// ---- from shape.gen.rs ----

/// `shape.add`: Addition of sizes and indices
///
/// Adds two sizes or indices. If either operand is an error it will be
/// propagated to the result. The operands can be of type `size` or `index`. If
/// at least one of the operands can hold an error, i.e. if it is of type
/// `size`, the result must be of type `size`. If error propagation is not
/// possible because both operands are of type `index` then the result may be
/// of type `size` or `index`.
#[mlir::op(
    "shape.add",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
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
pub struct AddOp<'a> {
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
        accept add_accept_0 {
            input: r#"func.func @binary_ops(%lhs : index, %rhs : index) {
  %sum = shape.add %lhs, %rhs : index, index -> index
  %product = shape.mul %lhs, %rhs : index, index -> index
  return
}
"#,
            custom: r#"module {
  func.func @binary_ops(%arg0: index, %arg1: index) {
    %0 = shape.add %arg0, %arg1 : index, index -> index
    %1 = shape.mul %arg0, %arg1 : index, index -> index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "shape.add"(%arg0, %arg1) : (index, index) -> index
    %1 = "shape.mul"(%arg0, %arg1) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_accept_1 {
            input: r#"func.func @add_poison() -> !shape.size {
  %1 = shape.const_size 2
  %2 = ub.poison : !shape.size
  %result = shape.add %1, %2 : !shape.size, !shape.size -> !shape.size
  return %result : !shape.size
}
"#,
            custom: r#"module {
  func.func @add_poison() -> !shape.size {
    %c2 = shape.const_size 2
    %0 = ub.poison : !shape.size
    %1 = shape.add %c2, %0 : !shape.size, !shape.size -> !shape.size
    return %1 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.size, sym_name = "add_poison"}> ({
    %0 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %1 = "ub.poison"() <{value = #ub.poison}> : () -> !shape.size
    %2 = "shape.add"(%0, %1) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%2) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_accept_2 {
            input: r#"func.func @fold_add_size() -> !shape.size {
  %c2 = shape.const_size 2
  %c3 = shape.const_size 3
  %result = shape.add %c2, %c3 : !shape.size, !shape.size -> !shape.size
  return %result : !shape.size
}
"#,
            custom: r#"module {
  func.func @fold_add_size() -> !shape.size {
    %c2 = shape.const_size 2
    %c3 = shape.const_size 3
    %0 = shape.add %c2, %c3 : !shape.size, !shape.size -> !shape.size
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.size, sym_name = "fold_add_size"}> ({
    %0 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %1 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %2 = "shape.add"(%0, %1) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%2) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

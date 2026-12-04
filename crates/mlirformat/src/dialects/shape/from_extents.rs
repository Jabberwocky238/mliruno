#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.from_extents`: Creates a shape from extents
///
/// Creates a shape from multiple SSA values representing the extents of
/// the shape.
///
/// ```mlir
/// // Rank 2 shape.
/// %s0 = shape.from_extents %a, %b
/// // Rank 0 shape.
/// %s1 = shape.from_extents
/// ```
#[mlir::op(
    "shape.from_extents",
    format = "$extents attr-dict `:` type($extents)",
    results(shape),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "extents" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "shape" = Tp::Dialect("shape.shape")
    )
)]
pub struct FromExtentsOp<'a> {
    #[slot(extents_ty)]
    pub extents: Vec<ValueId>,
    pub extents_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.shape")]
    pub shape: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept from_extents_accept_0 {
            input: r#"func.func @from_extents_poison() -> !shape.shape {
  %0 = ub.poison : index
  %ret = shape.from_extents %0 : index
  return %ret : !shape.shape
}
"#,
            custom: r#"module {
  func.func @from_extents_poison() -> !shape.shape {
    %0 = ub.poison : index
    %1 = shape.from_extents %0 : index
    return %1 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "from_extents_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "shape.from_extents"(%0) : (index) -> !shape.shape
    "func.return"(%1) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_extents_accept_1 {
            input: r#"func.func @no_fold(%arg0: index) -> !shape.shape {
  %e0 = arith.constant 3 : index
  %ret = shape.from_extents %e0, %arg0 : index, index
  return %ret : !shape.shape
}
"#,
            custom: r#"module {
  func.func @no_fold(%arg0: index) -> !shape.shape {
    %c3 = arith.constant 3 : index
    %0 = shape.from_extents %c3, %arg0 : index, index
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> !shape.shape, sym_name = "no_fold"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 3 : index}> : () -> index
    %1 = "shape.from_extents"(%0, %arg0) : (index, index) -> !shape.shape
    "func.return"(%1) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_extents_accept_2 {
            input: r#"func.func @fold_const_size() -> !shape.shape {
  %e0 = shape.const_size 3
  %e1 = shape.const_size 5
  %ret = shape.from_extents %e0, %e1 : !shape.size, !shape.size
  return %ret : !shape.shape
}
"#,
            custom: r#"module {
  func.func @fold_const_size() -> !shape.shape {
    %c3 = shape.const_size 3
    %c5 = shape.const_size 5
    %0 = shape.from_extents %c3, %c5 : !shape.size, !shape.size
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "fold_const_size"}> ({
    %0 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %1 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %2 = "shape.from_extents"(%0, %1) : (!shape.size, !shape.size) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_extents_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "from_extents_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "shape.from_extents"() : () -> !shape.shape
    "func.return"(%1) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @from_extents_poison() -> !shape.shape {
    %0 = ub.poison : index
    %1 = shape.from_extents  : 
    return %1 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "from_extents_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "shape.from_extents"() : () -> !shape.shape
    "func.return"(%1) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

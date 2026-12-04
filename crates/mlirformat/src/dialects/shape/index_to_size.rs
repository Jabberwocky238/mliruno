#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.index_to_size`: Converts a standard index to a shape size
///
/// Converts a standard index to a `shape.size`. This operation and its
/// inverse, `size_to_index`, facilitate index conversion between the standard
/// and the shape dialect.
///
/// The behavior is undefined for negative indices.
#[mlir::op(
    "shape.index_to_size",
    format = "$arg attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::Index]),
    types(
        "arg" = Tp::Index,
        "result" = Tp::Dialect("shape.size")
    )
)]
pub struct IndexToSizeOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    #[dtype(is = "!shape.size")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept index_to_size_accept_0 {
            input: r#"func.func @nonfoldable_index_to_size(%ci : index) -> !shape.size {
  %cs = shape.index_to_size %ci
  return %cs : !shape.size
}
"#,
            custom: r#"module {
  func.func @nonfoldable_index_to_size(%arg0: index) -> !shape.size {
    %0 = shape.index_to_size %arg0
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> !shape.size, sym_name = "nonfoldable_index_to_size"}> ({
  ^bb0(%arg0: index):
    %0 = "shape.index_to_size"(%arg0) : (index) -> !shape.size
    "func.return"(%0) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_to_size_accept_1 {
            input: r#"func.func @const_index_to_size() -> !shape.size {
  %ci = arith.constant 123 : index
  %cs = shape.index_to_size %ci
  return %cs : !shape.size
}
"#,
            custom: r#"module {
  func.func @const_index_to_size() -> !shape.size {
    %c123 = arith.constant 123 : index
    %0 = shape.index_to_size %c123
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.size, sym_name = "const_index_to_size"}> ({
    %0 = "arith.constant"() <{value = 123 : index}> : () -> index
    %1 = "shape.index_to_size"(%0) : (index) -> !shape.size
    "func.return"(%1) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_to_size_accept_2 {
            input: r#"func.func @index_to_size_to_index(%index : index) -> index {
  %size = shape.index_to_size %index
  %result = shape.size_to_index %size : !shape.size
  return %result : index
}
"#,
            custom: r#"module {
  func.func @index_to_size_to_index(%arg0: index) -> index {
    %0 = shape.index_to_size %arg0
    %1 = shape.size_to_index %0 : !shape.size
    return %1 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "index_to_size_to_index"}> ({
  ^bb0(%arg0: index):
    %0 = "shape.index_to_size"(%arg0) : (index) -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

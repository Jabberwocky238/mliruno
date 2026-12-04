#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.size_to_index`: Casts between index types of the shape and standard dialect
///
/// Converts a `shape.size` to a standard index. This operation and its
/// inverse, `index_to_size`, facilitate index conversion between the standard
/// and the shape dialect. The behavior is undefined for unknown and invalid
/// arguments.
#[mlir::op(
    "shape.size_to_index",
    format = "$arg attr-dict `:` type($arg)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types(
        "arg" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index
        ]),
        "result" = Tp::Index
    )
)]
pub struct SizeToIndexOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept size_to_index_accept_0 {
            input: r#"func.func @fold_index_cast_on_index(%arg: index) -> index {
  %0 = shape.size_to_index %arg : index
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @fold_index_cast_on_index(%arg0: index) -> index {
    %0 = shape.size_to_index %arg0 : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "fold_index_cast_on_index"}> ({
  ^bb0(%arg0: index):
    %0 = "shape.size_to_index"(%arg0) : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept size_to_index_accept_1 {
            input: r#"func.func @nonfoldable_size_to_index(%cs : !shape.size) -> index {
  %ci = shape.size_to_index %cs : !shape.size
  return %ci : index
}
"#,
            custom: r#"module {
  func.func @nonfoldable_size_to_index(%arg0: !shape.size) -> index {
    %0 = shape.size_to_index %arg0 : !shape.size
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.size) -> index, sym_name = "nonfoldable_size_to_index"}> ({
  ^bb0(%arg0: !shape.size):
    %0 = "shape.size_to_index"(%arg0) : (!shape.size) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept size_to_index_accept_2 {
            input: r#"func.func @const_size_to_index() -> index {
  %cs = shape.const_size 123
  %ci = shape.size_to_index %cs : !shape.size
  return %ci : index
}
"#,
            custom: r#"module {
  func.func @const_size_to_index() -> index {
    %c123 = shape.const_size 123
    %0 = shape.size_to_index %c123 : !shape.size
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "const_size_to_index"}> ({
    %0 = "shape.const_size"() <{value = 123 : index}> : () -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

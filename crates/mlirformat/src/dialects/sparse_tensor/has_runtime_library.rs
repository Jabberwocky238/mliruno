#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.has_runtime_library`: Indicates whether running in runtime/codegen mode
///
/// Returns a boolean value that indicates whether the sparsifier runs in
/// runtime library mode or not. For testing only! This operation is useful
/// for writing test cases that require different code depending on
/// runtime/codegen mode.
///
/// Example:
///
/// ```mlir
/// %has_runtime = sparse_tensor.has_runtime_library
/// scf.if %has_runtime {
///   ...
/// }
/// ```
#[mlir::op(
    "sparse_tensor.has_runtime_library",
    format = "attr-dict",
    results(result),
    kinds(results = [K::Integer]),
    types("result" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct HasRuntimeLibraryOp<'a> {
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept has_runtime_library_accept_0 {
            input: r#"func.func @sparse_has_runtime() -> i1 {
  %has_runtime = sparse_tensor.has_runtime_library
  return %has_runtime : i1
}
"#,
            custom: r#"module {
  func.func @sparse_has_runtime() -> i1 {
    %0 = sparse_tensor.has_runtime_library
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i1, sym_name = "sparse_has_runtime"}> ({
    %0 = "sparse_tensor.has_runtime_library"() : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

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
#[mlir::op("sparse_tensor.has_runtime_library", format = "attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct HasRuntimeLibraryOp<'a> {
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

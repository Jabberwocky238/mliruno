#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.linker_options`: Options to pass to the linker when the object file is linked
///
/// Pass the given options to the linker when the resulting object file is linked.
/// This is used extensively on Windows to determine the C runtime that the object
/// files should link against.
///
/// Examples:
/// ```mlir
/// // Link against the MSVC static threaded CRT.
/// llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
///
/// // Link against aarch64 compiler-rt builtins
/// llvm.linker_options ["-l", "clang_rt.builtins-aarch64"]
/// ```
#[mlir::op("llvm.linker_options", format = "$options attr-dict")]
pub struct LinkerOptionsOp<'a> {
    pub options: Attribute<'a>,
}

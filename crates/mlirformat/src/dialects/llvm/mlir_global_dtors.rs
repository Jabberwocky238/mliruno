#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.global_dtors`: LLVM dialect global_dtors.
///
/// Specifies a list of destructor functions and priorities. The functions
/// referenced by this array will be called in descending order of priority
/// (i.e. highest first) when the module is unloaded. The order of functions
/// with the same priority is not defined. This operation is translated to
/// LLVM's global_dtors global variable. The destruction functions are run at
/// load time. However, if the associated data is not `#llvm.zero`, functions
/// only run if the data is not discarded.
///
/// Examples:
///
/// ```mlir
/// llvm.func @dtor() {
///   llvm.return
/// }
/// llvm.mlir.global_dtors dtors = [@dtor], priorities = [0],
///                                data = [#llvm.zero]
/// ```
#[mlir::op("llvm.mlir.global_dtors", format = "`dtors` `=` $dtors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict")]
pub struct GlobalDtorsOp<'a> {
    pub dtors: Attribute<'a>,
    pub priorities: Attribute<'a>,
    pub data: Attribute<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.global_ctors`: LLVM dialect global_ctors.
///
/// Specifies a list of constructor functions, priorities, and associated data.
/// The functions referenced by this array will be called in ascending order
/// of priority (i.e. lowest first) when the module is loaded. The order of
/// functions with the same priority is not defined. This operation is
/// translated to LLVM's global_ctors global variable. The initializer
/// functions are run at load time. However, if the associated data is not
/// `#llvm.zero`, functions only run if the data is not discarded.
///
/// Examples:
///
/// ```mlir
/// llvm.func @ctor() {
///   ...
///   llvm.return
/// }
/// llvm.mlir.global_ctors ctors = [@ctor], priorities = [0],
///                                data = [#llvm.zero]
/// ```
#[mlir::op("llvm.mlir.global_ctors", format = "`ctors` `=` $ctors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict")]
pub struct GlobalCtorsOp<'a> {
    pub ctors: Attribute<'a>,
    pub priorities: Attribute<'a>,
    pub data: Attribute<'a>,
}

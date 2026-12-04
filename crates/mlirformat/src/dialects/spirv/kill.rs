#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Kill`: Deprecated (use OpTerminateInvocation or OpDemoteToHelperInvocation).
///
/// Fragment-shader discard.
///
/// Ceases all further processing in any invocation that executes it: Only
/// instructions these invocations executed before OpKill have observable
/// side effects. If this instruction is executed in non-uniform control
/// flow, all subsequent control flow is non-uniform (for invocations that
/// continue to execute).
///
/// This instruction must be the last instruction in a block.
///
/// This instruction is only valid in the Fragment Execution Model.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.Kill
/// ```
#[mlir::op("spirv.Kill", format = "attr-dict", traits(IsTerminator))]
pub struct KillOp<'a> {
}

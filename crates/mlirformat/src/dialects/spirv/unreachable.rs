#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Unreachable`: Behavior is undefined if this instruction is executed.
///
/// This instruction must be the last instruction in a block.
#[mlir::op("spirv.Unreachable", format = "attr-dict", traits(IsTerminator))]
pub struct UnreachableOp<'a> {
}

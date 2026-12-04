#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EndPrimitive`: Finish the current primitive and start a new one. No vertex is emitted.
///
/// This instruction must only be used when only one stream is present.
///
/// #### Example:
///
/// ```mlir
/// spirv.EndPrimitive
/// ```
#[mlir::op("spirv.EndPrimitive", format = "attr-dict")]
pub struct EndPrimitiveOp<'a> {
}

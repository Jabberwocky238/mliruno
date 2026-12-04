#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EmitVertex`: Emits the current values of all output variables to the current output     primitive. After execution, the values of all output variables are     undefined.
///
/// This instruction must only be used when only one stream is present.
///
/// #### Example:
///
/// ```mlir
/// spirv.EmitVertex
/// ```
#[mlir::op("spirv.EmitVertex", format = "attr-dict")]
pub struct EmitVertexOp<'a> {
}

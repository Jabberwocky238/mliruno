#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The wasmssa ops of a custom form of MLIR's C++: `wasmssa.func`, a function whose arguments
// are references to the locals of its parameters


// ---- from wasmssa.gen.rs ----

/// `wasmssa.abs`: Floating point absolute value
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.abs %b : f32
/// ```
#[mlir::op("wasmssa.abs", format = "$src`:` type($src) attr-dict", results(result))]
pub struct AbsOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}

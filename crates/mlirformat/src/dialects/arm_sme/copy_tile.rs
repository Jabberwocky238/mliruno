#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_sme.gen.rs ----

/// `arm_sme.copy_tile`: Copies an SME tile value
///
/// Copies an SME "virtual tile" value to a new SSA value. This operation is
/// primarily intended to be used to normalize the IR prior to tile allocation.
///
/// Example:
///
/// ```mlir
/// %copy = arm_sme.copy_tile %tile : vector<[4]x[4]xf32>
/// ```
#[mlir::op("arm_sme.copy_tile", format = "$tile attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CopyTileOp<'a> {
    #[slot(result)]
    pub tile: ValueId,
    pub result: Type<'a>,
}

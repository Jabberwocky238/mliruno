#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.zero`: Creates a zero-initialized value of SME virtual tile type
///
/// Creates a new SME "virtual tile" value within a function. The contents of
/// the tile returned from this operation are zero-initialized.
///
/// Example 1: Zero an 8-bit element ZA tile.
///
/// ```mlir
/// %0 = arm_sme.zero : vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Zero a 64-bit element ZA tile.
///
/// ```mlir
/// %0 = arm_sme.zero : vector<[2]x[2]xi64>
/// ```
#[mlir::op("arm_sme.zero", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ZeroOp<'a> {
    pub res: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.get_tile`: Creates an undefined value of SME virtual tile type
///
/// Creates a new SME "virtual tile" value within a function. The contents of
/// the tile returned from this operation are undefined.
///
/// Example 1:
///
/// ```mlir
/// // Create an 8-bit element "virtual tile" value:
/// %za0_b = arm_sme.get_tile: vector<[16]x[16]xi8>
/// ```
///
/// Example 2:
///
/// ```mlir
/// // Create two 16-bit element "virtual tiles" values:
/// %za0_h = arm_sme.get_tile : vector<[8]x[8]xi16>
/// %za1_h = arm_sme.get_tile : vector<[8]x[8]xi16>
/// ```
///
/// Example 3:
/// ```mlir
/// // Create an 128-bit element "virtual tile" value:
/// %za0_q = arm_sme.get_tile : vector<[1]x[1]xi128>
/// ```
#[mlir::op("arm_sme.get_tile", format = "attr-dict `:` type($tile)", results(tile), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetTileOp<'a> {
    pub tile: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.convert_to_svbool`: Convert a SVE predicate type to a svbool type
///
/// Converts SVE predicate types (or vectors of predicate types, e.g.
/// `vector<4x[4]xi1>`) to svbool types. Note: Only the trailing dimension can
/// be scalable.
///
/// Example 1: Convert a 1-D SVE predicate to a svbool mask.
/// ```mlir
/// %source = vector.create_mask %dim_size : vector<[4]xi1>
/// %result = arm_sve.convert_to_svbool %source : vector<[4]xi1>
/// // => Results in vector<[16]xi1>
/// ```
///
/// Example 2: Convert a 2-D mask of SVE predicates to a svbool mask.
/// ```mlir
/// %source = vector.create_mask %c2, %dim_size : vector<2x[2]xi1>
/// %result = arm_sve.convert_to_svbool %source : vector<2x[2]xi1>
/// // => Results in vector<2x[16]xi1>
/// ```
///
/// ---
///
/// A `svbool` is the smallest SVE predicate type that has a in-memory
/// representation (and maps to a full predicate register). In MLIR `svbool` is
/// represented as `vector<[16]xi1>`. Smaller SVE predicate types
/// (`vector<[1|2|4|8]xi1>`) must be converted to a `svbool` before they can be
/// stored.
#[mlir::op("arm_sve.convert_to_svbool", format = "$source attr-dict `:` type($source)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct ConvertToSvboolOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(svbool = source_ty)]
    pub result: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.step`: A linear sequence of values from 0 to N
///
/// A `step` operation produces a 1-D vector representing a linear sequence from
/// 0 to N-1, where N is the number of elements in the `result` vector.
///
/// The result element type must be `index` or a signless integer of at least 8
/// bits. If the sequence value exceeds the allowed limit for the element type
/// then the result for that lane is truncated.
///
/// Supports fixed-width and scalable vectors.
///
/// Examples:
///
/// ```mlir
/// %0 = vector.step : vector<4xindex>   // [0, 1, 2, 3]
/// %1 = vector.step : vector<4xi32>     // [0, 1, 2, 3]
/// %2 = vector.step : vector<258xi8>    // [0, 1, .., 255, 0, 1]
/// %3 = vector.step : vector<[4]xindex> // [0, 1, .., <vscale * 4 - 1>]
/// ```
#[mlir::op("vector.step", format = "attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Vector]))]
pub struct StepOp<'a> {
    pub result: Type<'a>,
}

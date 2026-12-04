#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.operation`: Define a new operation
///
/// `irdl.operation` defines a new operation belonging to the `irdl.dialect`
/// parent.
///
/// Operations can define constraints on their operands and results with the
/// `irdl.results` and `irdl.operands` operations. If these operations are not
/// present in the region, the results or operands are expected to be empty.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   irdl.operation @norm {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.results(%0)
///     irdl.operands(%1)
///   }
/// }
/// ```
///
/// The above program defines an operation `norm` inside the dialect `cmath`.
/// The operation expects a single operand of base type `cmath.complex`, and
/// returns a single result of the element type of the operand.
#[mlir::op("irdl.operation", format = "$sym_name attr-dict-with-keyword custom<SingleBlockRegion>($body)", traits(AtMostOneChildOf = [OperandsOp, ResultsOp, AttributesOp, RegionsOp], HasParent = [DialectOp], IsIsolatedFromAbove, NoRegionArguments, NoTerminator), ods("sym_name" = C::Str))]
pub struct OperationOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}

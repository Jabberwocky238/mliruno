#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.pdl_match`: Finds ops that match the named PDL pattern
///
/// Find Payload IR ops nested within the Payload IR op associated with the
/// operand that match the PDL pattern identified by its name. The pattern is
/// expected to be defined in the closest surrounding `WithPDLPatternsOp`.
///
/// Produces a Transform IR value associated with the list of Payload IR ops
/// that matched the pattern. The order of results in the list is that of the
/// Operation::walk, clients are advised not to rely on a specific order though.
/// If the operand is associated with multiple Payload IR ops, finds matching
/// ops nested within each of those and produces a single list containing all
/// of the matched ops.
///
/// The transformation is considered successful regardless of whether some
/// Payload IR ops actually matched the pattern and only fails if the pattern
/// could not be looked up or compiled.
#[mlir::op("transform.pdl_match", format = "$pattern_name `in` $root attr-dict `:` functional-type($root, $matched)", results(matched))]
pub struct PDLMatchOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub pattern_name: Attribute<'a>,
    pub root_ty: Type<'a>,
    pub matched: Type<'a>,
}

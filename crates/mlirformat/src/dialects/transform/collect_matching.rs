#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.collect_matching`: Collects all payload ops that match the given named matcher
///
/// Collects operations or other payload IR objects nested under `root`
/// (inclusive) that match the given matcher expressed as a named sequence. The
/// matcher sequence must accept exactly one argument that it is not allowed to
/// modify. It must yield as many values as this op has results. Each of the
/// yielded values must be associated with exactly one payload object. If any
/// operation in the matcher sequence produces a silenceable failure, the
/// matcher advances to the next payload operation in the walk order without
/// finishing the sequence.
///
/// The i-th result of this operation is constructed by concatenating the i-th
/// yielded payload IR objects of all successful matcher sequence applications.
/// All results are guaranteed to be mapped to the same number of payload IR
/// objects.
///
/// The operation succeeds unless the matcher sequence produced a definite
/// failure for any invocation.
#[mlir::op("transform.collect_matching", format = "$matcher `in` $root attr-dict `:` functional-type($root, $results)", results(results), effects(custom), ods("matcher" = C::SymbolRef))]
pub struct CollectMatchingOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub matcher: Attribute<'a>,
    pub root_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

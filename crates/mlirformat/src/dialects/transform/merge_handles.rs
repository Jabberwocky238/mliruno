#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.merge_handles`: Merges handles into one pointing to the union of payload ops
///
/// Creates a new Transform IR handle value that points to the same Payload IR
/// operations/values/parameters as the operand handles. The Payload IR elements
/// are listed in the same order as they are in the operand handles, grouped by
/// operand handle, e.g., all Payload IR associated with the first handle comes
/// first, then all Payload IR associated with the second handle and so on. If
/// `deduplicate` is set, do not add the given Payload IR operation, value, or
/// parameter more than once to the final list regardless of it coming from the
/// same or different handles. Consumes the operands and produces a new handle.
#[mlir::op("transform.merge_handles", format = "(`deduplicate` $deduplicate^)? $handles attr-dict `:` type($result)", results(result), traits(SameOperandsAndResultType), effects(custom), ods("deduplicate" = C::Unit))]
pub struct MergeHandlesOp<'a> {
    #[slot(result)]
    pub handles: Vec<ValueId>,
    pub deduplicate: bool,
    pub result: Type<'a>,
}

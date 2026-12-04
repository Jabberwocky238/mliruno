#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.yield`: Yields operation handles from a transform IR region
///
/// This terminator operation yields operation handles from regions of the
/// transform IR ops back to the containing op. It is not itself associated with
/// any transformation on the payload IR and is used for flow purposes only.
#[mlir::op("transform.yield", format = "$operands attr-dict (`:` type($operands)^)?", traits(IsTerminator), effects(custom))]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

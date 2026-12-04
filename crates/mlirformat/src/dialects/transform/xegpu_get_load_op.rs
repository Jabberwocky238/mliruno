#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.get_load_op`: Get a handle to the load_nd op in producer chain of a value.
///
/// Traces the producers of the given value until an `xegpu.load_nd` or
/// `xegpu.load` op is found. Returns a handle to it. Currently traces
/// producers by following only the first operand of producer ops.
#[mlir::op("transform.xegpu.get_load_op", format = "$target attr-dict `:` functional-type($target, $loadNdHandle)", results(load_nd_handle))]
pub struct GetLoadOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    #[dtype(name = "loadNdHandle")]
    pub load_nd_handle: Type<'a>,
}

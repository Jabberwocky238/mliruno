#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.flush`: flush construct
///
/// The flush construct executes the OpenMP flush operation. This operation
/// makes a thread's temporary view of memory consistent with memory and
/// enforces an order on the memory operations of the variables explicitly
/// specified or implied.
#[mlir::op("omp.flush", format = "( `(` $varList^ `:` type($varList) `)` )? attr-dict")]
pub struct FlushOp<'a> {
    #[slot(var_list_ty, name = "varList")]
    pub var_list: Vec<ValueId>,
    pub var_list_ty: Vec<Type<'a>>,
}

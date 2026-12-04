#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.yield`: Terminates and yields values from vector regions.
///
/// "vector.yield" yields an SSA value from the Vector dialect op region and
/// terminates the regions. The semantics of how the values are yielded is
/// defined by the parent operation.
/// If "vector.yield" has any operands, the operands must correspond to the
/// parent operation's results.
/// If the parent operation defines no value the vector.yield may be omitted
/// when printing the region.
#[mlir::op("vector.yield", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The async ops of custom forms MLIR's C++ reads and prints: `async.execute`


// ---- from async.gen.rs ----

/// `async.add_to_group`: adds an async token or value to the group
///
/// The `async.add_to_group` adds an async token or value to the async group.
/// Returns the rank of the added element in the group. This rank is fixed
/// for the group lifetime.
///
/// Example:
///
/// ```mlir
/// %0 = async.create_group %size : !async.group
/// %1 = ... : !async.token
/// %2 = async.add_to_group %1, %0 : !async.token
/// ```
#[mlir::op("async.add_to_group", format = "$operand `,` $group `:` type($operand) attr-dict", results(rank), kinds(results = [K::Index]))]
pub struct AddToGroupOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(group_ty)]
    pub group: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = "!async.group")]
    pub group_ty: Type<'a>,
    #[dtype(is = index)]
    pub rank: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.add_to_group`: adds an async token or value to the group
///
/// The `async.runtime.add_to_group` adds an async token or value to the async
/// group. Returns the rank of the added element in the group.
#[mlir::op("async.runtime.add_to_group", format = "$operand `,` $group attr-dict `:` type($operand)", results(rank), kinds(results = [K::Index]))]
pub struct RuntimeAddToGroupOp<'a> {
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

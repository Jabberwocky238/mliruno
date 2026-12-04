#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.create_group`: creates an async runtime group
///
/// The `async.runtime.create_group` operation creates an async dialect group
/// of the given size. Group created in the empty state.
#[mlir::op("async.runtime.create_group", format = "$size `:` type($result) attr-dict", results(result), kinds(operands = [K::Index]))]
pub struct RuntimeCreateGroupOp<'a> {
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(is = index)]
    pub size_ty: Type<'a>,
    #[dtype(is = "!async.group")]
    pub result: Type<'a>,
}

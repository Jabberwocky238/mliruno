#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.create_group`: creates an empty async group
///
/// The `async.create_group` allocates an empty async group. Async tokens or
/// values can be added to this group later. The size of the group must be
/// specified at construction time, and `await_all` operation will first
/// wait until the number of added tokens or values reaches the group size.
///
/// Example:
///
/// ```mlir
/// %size = ... : index
/// %group = async.create_group %size : !async.group
/// ...
/// async.await_all %group
/// ```
#[mlir::op("async.create_group", format = "$size `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Index]))]
pub struct CreateGroupOp<'a> {
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(is = index)]
    pub size_ty: Type<'a>,
    #[dtype(is = "!async.group")]
    pub result: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.await_all`: waits for the all async tokens or values in the group to become ready
///
/// The `async.await_all` operation waits until all the tokens or values in the
/// group become ready.
///
/// Example:
///
/// ```mlir
/// %0 = async.create_group %size : !async.group
///
/// %1 = ... : !async.token
/// %2 = async.add_to_group %1, %0 : !async.token
///
/// %3 = ... : !async.token
/// %4 = async.add_to_group %2, %0 : !async.token
///
/// async.await_all %0
/// ```
#[mlir::op("async.await_all", format = "$operand attr-dict")]
pub struct AwaitAllOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = "!async.group")]
    pub operand_ty: Type<'a>,
}

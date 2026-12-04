#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.await`: waits for the argument to become ready
///
/// The `async.await` operation waits until the argument becomes ready, and for
/// the `async.value` arguments it unwraps the underlying value
///
/// Example:
///
/// ```mlir
/// %0 = ... : !async.token
/// async.await %0 : !async.token
///
/// %1 = ... : !async.value<f32>
/// %2 = async.await %1 : !async.value<f32>
/// ```
#[mlir::op("async.await", format = "$operand `:` custom<AwaitResultType>( type($operand), type($result) ) attr-dict", results(result))]
pub struct AwaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

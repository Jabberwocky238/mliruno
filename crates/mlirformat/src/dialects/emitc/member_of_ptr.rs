#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.member_of_ptr`: Member of pointer operation
///
/// With the `emitc.member_of_ptr` operation the member access operator `->`
/// can be applied.
///
/// Example:
///
/// ```mlir
/// %0 = "emitc.member_of_ptr" (%arg0) {member = "a"}
///     : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>)
///     -> !emitc.lvalue<i32>
/// %1 = "emitc.member_of_ptr" (%arg0) {member = "b"}
///     : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>)
///     -> !emitc.array<2xi32>
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op("emitc.member_of_ptr", results(result), ods("member" = C::Str))]
pub struct MemberOfPtrOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub member: Attribute<'a>,
    #[dtype(strip = "emitc.lvalue")]
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

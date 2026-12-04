#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.member`: Member operation
///
/// With the `emitc.member` operation the member access operator `.` can be
/// applied.
///
/// Example:
///
/// ```mlir
/// %0 = "emitc.member" (%arg0) {member = "a"}
///     : (!emitc.opaque<"mystruct">) -> i32
/// %0 = "emitc.member" (%arg0) {member = "a"}
///     : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
/// %1 = "emitc.member" (%arg0) {member = "b"}
///     : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op("emitc.member", results(result), ods("member" = C::Str))]
pub struct MemberOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub member: Attribute<'a>,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

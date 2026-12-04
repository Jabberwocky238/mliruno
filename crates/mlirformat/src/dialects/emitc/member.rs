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
#[mlir::op(
    "emitc.member",
    results(result),
    ods("member" = C::Str),
    types("operand" = Tp::Or(&[
        Tp::Dialect("emitc.opaque"),
        Tp::Dialect("emitc.lvalue")
    ]))
)]
pub struct MemberOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub member: Attribute<'a>,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept member_upstream {
            input: r#"emitc.func @return_two(%arg0: i32, %arg1: i32) -> !emitc.opaque<"struct return_i32_i32"> {
  %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>
  %1 = "emitc.member"(%0) <{member = "field0"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
  assign %arg0 : i32 to %1 : <i32>
  %2 = "emitc.member"(%0) <{member = "field1"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
  assign %arg1 : i32 to %2 : <i32>
  %3 = load %0 : <!emitc.opaque<"struct return_i32_i32">>
  return %3 : !emitc.opaque<"struct return_i32_i32">
}
"#,
            custom: r#"module {
  emitc.func @return_two(%arg0: i32, %arg1: i32) -> !emitc.opaque<"struct return_i32_i32"> {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>
    %1 = "emitc.member"(%0) <{member = "field0"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
    assign %arg0 : i32 to %1 : <i32>
    %2 = "emitc.member"(%0) <{member = "field1"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
    assign %arg1 : i32 to %2 : <i32>
    %3 = load %0 : <!emitc.opaque<"struct return_i32_i32">>
    return %3 : !emitc.opaque<"struct return_i32_i32">
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32, i32) -> !emitc.opaque<"struct return_i32_i32">, sym_name = "return_two"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>
    %1 = "emitc.member"(%0) <{member = "field0"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %arg0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.member"(%0) <{member = "field1"}> : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.lvalue<i32>
    "emitc.assign"(%2, %arg1) : (!emitc.lvalue<i32>, i32) -> ()
    %3 = "emitc.load"(%0) : (!emitc.lvalue<!emitc.opaque<"struct return_i32_i32">>) -> !emitc.opaque<"struct return_i32_i32">
    "emitc.return"(%3) : (!emitc.opaque<"struct return_i32_i32">) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

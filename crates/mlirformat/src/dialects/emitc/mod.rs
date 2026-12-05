//! The `emitc` dialect, as upstream's `EmitC.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use core::fmt;
use core::fmt::Write;
use crate::Str;
use alloc::vec::Vec;
use core::fmt::Display;
use crate::Dim;
use crate::Extended;
use crate::FloatKind;
use crate::ShapedKind;
use crate::Type;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::ValueId;

mod _types;
pub use _types::*;
mod add;
pub use add::*;
mod address_of;
pub use address_of::*;
mod assign;
pub use assign::*;
mod bitwise_and;
pub use bitwise_and::*;
mod bitwise_left_shift;
pub use bitwise_left_shift::*;
mod bitwise_not;
pub use bitwise_not::*;
mod bitwise_or;
pub use bitwise_or::*;
mod bitwise_right_shift;
pub use bitwise_right_shift::*;
mod bitwise_xor;
pub use bitwise_xor::*;
mod call;
pub use call::*;
mod call_opaque;
pub use call_opaque::*;
mod cast;
pub use cast::*;
mod class;
pub use class::*;
mod cmp;
pub use cmp::*;
mod conditional;
pub use conditional::*;
mod constant;
pub use constant::*;
mod declare_func;
pub use declare_func::*;
mod dereference;
pub use dereference::*;
mod div;
pub use div::*;
mod r#do;
pub use r#do::*;
mod expression;
pub use expression::*;
mod field;
pub use field::*;
mod file;
pub use file::*;
mod r#for;
pub use r#for::*;
mod func;
pub use func::*;
mod get_field;
pub use get_field::*;
mod get_global;
pub use get_global::*;
mod global;
pub use global::*;
mod r#if;
pub use r#if::*;
mod include;
pub use include::*;
mod literal;
pub use literal::*;
mod load;
pub use load::*;
mod logical_and;
pub use logical_and::*;
mod logical_not;
pub use logical_not::*;
mod logical_or;
pub use logical_or::*;
mod member;
pub use member::*;
mod member_call_opaque;
pub use member_call_opaque::*;
mod member_of_ptr;
pub use member_of_ptr::*;
mod mul;
pub use mul::*;
mod rem;
pub use rem::*;
mod r#return;
pub use r#return::*;
mod sub;
pub use sub::*;
mod subscript;
pub use subscript::*;
mod switch;
pub use switch::*;
mod unary_minus;
pub use unary_minus::*;
mod unary_plus;
pub use unary_plus::*;
mod variable;
pub use variable::*;
mod verbatim;
pub use verbatim::*;
mod r#yield;
pub use r#yield::*;

/// The `emitc` dialect.
#[mlir::dialect(
    "emitc",
    ops = [
        AddOp<'a>,
        crate::dialects::emitc::AddressOfOp<'a>,
        AssignOp<'a>,
        BitwiseAndOp<'a>,
        BitwiseLeftShiftOp<'a>,
        BitwiseNotOp<'a>,
        BitwiseOrOp<'a>,
        BitwiseRightShiftOp<'a>,
        BitwiseXorOp<'a>,
        CallOp<'a>,
        CallOpaqueOp<'a>,
        CastOp<'a>,
        ClassOp<'a>,
        CmpOp<'a>,
        ConditionalOp<'a>,
        ConstantOp<'a>,
        DeclareFuncOp<'a>,
        crate::dialects::emitc::DereferenceOp<'a>,
        DivOp<'a>,
        DoOp<'a>,
        crate::dialects::emitc::ExpressionOp<'a>,
        FieldOp<'a>,
        FileOp<'a>,
        crate::dialects::emitc::ForOp<'a>,
        FuncOp<'a>,
        GetFieldOp<'a>,
        GetGlobalOp<'a>,
        GlobalOp<'a>,
        crate::dialects::emitc::IfOp<'a>,
        crate::dialects::emitc::IncludeOp<'a>,
        LiteralOp<'a>,
        LoadOp<'a>,
        LogicalAndOp<'a>,
        LogicalNotOp<'a>,
        LogicalOrOp<'a>,
        MemberCallOpaqueOp<'a>,
        MemberOfPtrOp<'a>,
        MemberOp<'a>,
        MulOp<'a>,
        RemOp<'a>,
        ReturnOp<'a>,
        SubOp<'a>,
        SubscriptOp<'a>,
        SwitchOp<'a>,
        UnaryMinusOp<'a>,
        UnaryPlusOp<'a>,
        VariableOp<'a>,
        VerbatimOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        MemoryEffectOpInterface(
            CastOp
        ),
        ConditionallySpeculatable(
            CastOp
        ),
        CastOpInterface(
            CastOp
        ),
        SymbolOpInterface(
            ClassOp,
            FieldOp,
            FuncOp,
            GlobalOp
        ),
        CallOpInterface(
            CallOp
        ),
        CallableOpInterface(
            FuncOp
        ),
        FunctionOpInterface(
            FuncOp
        )
    ]
)]
pub enum EmitcDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept emitc_combined_0 {
            input: r#"emitc.func @lvalue_variables(%v1: i32, %v2: i32) -> i32 {
  %val = emitc.mul %v1, %v2 : (i32, i32) -> i32
  %variable = "emitc.variable"() {value = #emitc.opaque<"">} : () -> !emitc.lvalue<i32> 
  emitc.assign %val : i32 to %variable : !emitc.lvalue<i32>
  %addr = emitc.address_of %variable : !emitc.lvalue<i32>
  emitc.call @zero (%addr) : (!emitc.ptr<i32>) -> ()
  %updated_val = emitc.load %variable : !emitc.lvalue<i32>
  %neg_one = "emitc.constant"() {value = -1 : i32} : () -> i32
  emitc.assign %neg_one : i32 to %variable : !emitc.lvalue<i32>
  emitc.return %updated_val : i32
}


emitc.func @zero(%arg0: !emitc.ptr<i32>) attributes {specifiers = ["extern"]}
"#,
            custom: r#"module {
  emitc.func @lvalue_variables(%arg0: i32, %arg1: i32) -> i32 {
    %0 = mul %arg0, %arg1 : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    assign %0 : i32 to %1 : <i32>
    %2 = address_of %1 : !emitc.lvalue<i32>
    call @zero(%2) : (!emitc.ptr<i32>) -> ()
    %3 = load %1 : <i32>
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    assign %4 : i32 to %1 : <i32>
    return %3 : i32
  }
  emitc.func @zero(!emitc.ptr<i32>) attributes {specifiers = ["extern"]}
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32, i32) -> i32, sym_name = "lvalue_variables"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.mul"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.address_of"(%1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "emitc.call"(%2) <{callee = @zero}> : (!emitc.ptr<i32>) -> ()
    %3 = "emitc.load"(%1) : (!emitc.lvalue<i32>) -> i32
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()
    "emitc.return"(%3) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (!emitc.ptr<i32>) -> (), specifiers = ["extern"], sym_name = "zero"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_combined_1 {
            input: r#"func.func @bitwise(%arg0: i32, %arg1: i32) -> () {
  %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
  %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
  %2 = emitc.bitwise_not %arg0 : (i32) -> i32
  %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
  %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
  %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32

  return
}
"#,
            custom: r#"module {
  func.func @bitwise(%arg0: i32, %arg1: i32) {
    %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
    %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
    %2 = emitc.bitwise_not %arg0 : (i32) -> i32
    %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
    %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
    %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.bitwise_and"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.bitwise_left_shift"(%arg0, %arg1) : (i32, i32) -> i32
    %2 = "emitc.bitwise_not"(%arg0) : (i32) -> i32
    %3 = "emitc.bitwise_or"(%arg0, %arg1) : (i32, i32) -> i32
    %4 = "emitc.bitwise_right_shift"(%arg0, %arg1) : (i32, i32) -> i32
    %5 = "emitc.bitwise_xor"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_combined_2 {
            input: r#"func.func @add_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  return
}

func.func @div_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.div" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @mul_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @rem(%arg0: i32, %arg1: i32) {
  %1 = "emitc.rem" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.sub" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>) {
  %1 = "emitc.sub" (%arg0, %arg1) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
  return
}
"#,
            custom: r#"module {
  func.func @add_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    return
  }
  func.func @div_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.div %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @mul_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @rem(%arg0: i32, %arg1: i32) {
    %0 = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>) {
    %0 = emitc.sub %arg0, %arg1 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg12: i32, %arg13: i32):
    %6 = "emitc.add"(%arg12, %arg13) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg10: !emitc.ptr<f32>, %arg11: i32):
    %5 = "emitc.add"(%arg10, %arg11) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg8: i32, %arg9: i32):
    %4 = "emitc.div"(%arg8, %arg9) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg6: i32, %arg7: i32):
    %3 = "emitc.mul"(%arg6, %arg7) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg4: i32, %arg5: i32):
    %2 = "emitc.rem"(%arg4, %arg5) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1 = "emitc.sub"(%arg2, %arg3) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>):
    %0 = "emitc.sub"(%arg0, %arg1) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_dialect_cover_0 {
            input: r##"emitc.include <"test.h">
emitc.include "test.h"

func.func @f(%arg0: i32, %f: !emitc.opaque<"int32_t">) {
  %1 = "emitc.call_opaque"() {callee = "blah"} : () -> i64
  emitc.call_opaque "foo" (%1) <{args = [
    0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index
  ]}> : (i64) -> ()
  return
}

emitc.declare_func @func

emitc.func @func(%arg0 : i32) {
  emitc.call_opaque "foo"(%arg0) : (i32) -> ()
  emitc.return
}

emitc.func @return_i32() -> i32 attributes {specifiers = ["static","inline"]} {
  %0 = emitc.call_opaque "foo"(): () -> i32
  emitc.return %0 : i32
}

emitc.func @call() -> i32 {
  %0 = emitc.call @return_i32() : () -> (i32)
  emitc.return %0 : i32
}

emitc.func private @extern(i32) attributes {specifiers = ["extern"]}

func.func @cast(%arg0: i32) {
  %1 = emitc.cast %arg0: i32 to f32
  return
}

func.func @cast_array_to_pointer(%arg0: !emitc.array<3xi32>) {
  %1 = emitc.cast %arg0: !emitc.array<3xi32> to !emitc.ptr<i32>
  return
}

func.func @c() {
  %1 = "emitc.constant"(){value = 42 : i32} : () -> i32
  %2 = "emitc.constant"(){value = 42 : index} : () -> !emitc.size_t
  %3 = "emitc.constant"(){value = 42 : index} : () -> !emitc.ssize_t
  %4 = "emitc.constant"(){value = 42 : index} : () -> !emitc.ptrdiff_t
  return
}

func.func @add_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">) {
  %1 = "emitc.add" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  %2 = "emitc.add" (%arg0, %arg2) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
  return
}

func.func @bitwise(%arg0: i32, %arg1: i32) -> () {
  %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
  %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
  %2 = emitc.bitwise_not %arg0 : (i32) -> i32
  %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
  %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
  %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
  return
}

func.func @cond(%cond: i1, %arg0: i32, %arg1: i32) -> () {
  %0 = emitc.conditional %cond, %arg0, %arg1 : i32
  return
}

func.func @div_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.div" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @div_float(%arg0: f32, %arg1: f32) {
  %1 = "emitc.div" (%arg0, %arg1) : (f32, f32) -> f32
  return
}

func.func @mul_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @mul_float(%arg0: f32, %arg1: f32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (f32, f32) -> f32
  return
}

func.func @rem(%arg0: i32, %arg1: i32) {
  %1 = "emitc.rem" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.sub" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">, %arg3: !emitc.ptr<f32>) {
  %1 = "emitc.sub" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  %2 = "emitc.sub" (%arg0, %arg2) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
  %3 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
  %4 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
  %5 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
  return
}

func.func @cmp(%arg0 : i32, %arg1 : f32, %arg2 : i64, %arg3 : f64, %arg4 : !emitc.opaque<"unsigned">, %arg5 : !emitc.opaque<"std::valarray<int>">, %arg6 : !emitc.opaque<"custom">) {
  %1 = "emitc.cmp" (%arg0, %arg0) {predicate = 0} : (i32, i32) -> i1
  %2 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
  %3 = "emitc.cmp" (%arg1, %arg1) {predicate = 1} : (f32, f32) -> i1
  %4 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
  %5 = "emitc.cmp" (%arg2, %arg2) {predicate = 2} : (i64, i64) -> i1
  %6 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
  %7 = "emitc.cmp" (%arg3, %arg3) {predicate = 3} : (f64, f64) -> i1
  %8 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
  %9 = "emitc.cmp" (%arg4, %arg4) {predicate = 4} : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
  %10 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
  %11 = "emitc.cmp" (%arg5, %arg5) {predicate = 5} : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
  %12 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
  %13 = "emitc.cmp" (%arg6, %arg6) {predicate = 6} : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
  %14 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
  return
}

func.func @logical(%arg0: i32, %arg1: i32) {
  %0 = emitc.logical_and %arg0, %arg1 : i32, i32
  %1 = emitc.logical_not %arg0 : i32
  %2 = emitc.logical_or %arg0, %arg1 : i32, i32
  return
}

func.func @unary(%arg0: i32) {
  %0 = emitc.unary_minus %arg0 : (i32) -> i32
  %1 = emitc.unary_plus %arg0 : (i32) -> i32
  return
}

func.func @test_if(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}

func.func @test_if_explicit_yield(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
     emitc.yield
  }
  return
}

func.func @test_if_else(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
    %0 = emitc.call_opaque "func_true"(%arg1) : (f32) -> i32
  } else {
    %0 = emitc.call_opaque "func_false"(%arg1) : (f32) -> i32
  }
  return
}

func.func @test_assign(%arg1: f32) {
  %v = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
  emitc.assign %arg1 : f32 to %v : !emitc.lvalue<f32>
  return
}

func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
  %c7 = "emitc.constant"() {value = 7 : i32} : () -> i32
  %q = emitc.expression %arg1, %c7 : (i32, i32) -> i32 {
    %a = emitc.rem %arg1, %c7 : (i32, i32) -> i32
    emitc.yield %a : i32
  }
  %r = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %q noinline : (i32, i32, i32, f32, f32, i32) -> i32 {
    %a = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    %b = emitc.call_opaque "bar" (%a, %arg2, %q) : (i32, i32, i32) -> (i32)
    %c = emitc.mul %arg3, %arg4 : (f32, f32) -> f32
    %d = emitc.cast %c : f32 to i32
    %e = emitc.sub %b, %d : (i32, i32) -> i32
    emitc.yield %e : i32
  }
  return %r : i32
}

func.func @test_expression_multiple_uses(%arg0: i32, %arg1: i32) -> i32 {
  %r = emitc.expression %arg0, %arg1 : (i32, i32) -> i32 {
    %a = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    %b = emitc.add %a, %arg0 : (i32, i32) -> i32
    %c = emitc.mul %b, %a : (i32, i32) -> i32
    emitc.yield %c : i32
  }
  return %r : i32
}

// CANON-LABEL:   func.func @test_expression_recurring_operands(
// CANON-SAME:      %[[ARG0:.*]]: i32,
// CANON-SAME:      %[[ARG1:.*]]: i32) -> i32 {
// CANON:           %[[EXPRESSION_0:.*]] = emitc.expression %[[ARG0]], %[[ARG1]] : (i32, i32) -> i32 {
// CANON:             %[[VAL_0:.*]] = rem %[[ARG0]], %[[ARG1]] : (i32, i32) -> i32
// CANON:             %[[VAL_1:.*]] = add %[[VAL_0]], %[[ARG0]] : (i32, i32) -> i32
// CANON:             %[[VAL_2:.*]] = mul %[[VAL_1]], %[[VAL_0]] : (i32, i32) -> i32
// CANON:             yield %[[VAL_2]] : i32
// CANON:           }
// CANON:           return %[[EXPRESSION_0]] : i32
// CANON:         }
func.func @test_expression_recurring_operands(%arg0: i32, %arg1: i32) -> i32 {
  %r = emitc.expression %arg0, %arg1, %arg0 : (i32, i32, i32) -> i32 {
  ^bb0(%x: i32, %y: i32, %z: i32):
    %a = emitc.rem %x, %y : (i32, i32) -> i32
    %b = emitc.add %a, %z : (i32, i32) -> i32
    %c = emitc.mul %b, %a : (i32, i32) -> i32
    emitc.yield %c : i32
  }
  return %r : i32
}

func.func @test_for(%arg0 : index, %arg1 : index, %arg2 : index) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 {
    %0 = emitc.call_opaque "func_const"(%i0) : (index) -> i32
  }
  return
}

func.func @test_for_explicit_yield(%arg0 : index, %arg1 : index, %arg2 : index) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 {
    %0 = emitc.call_opaque "func_const"(%i0) : (index) -> i32
    emitc.yield
  }
  return
}

func.func @test_for_not_index_induction(%arg0 : i16, %arg1 : i16, %arg2 : i16) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 : i16 {
    %0 = emitc.call_opaque "func_const"(%i0) : (i16) -> i32
  }
  return
}

func.func @test_subscript(%arg0 : !emitc.array<2x3xf32>, %arg1 : !emitc.ptr<i32>, %arg2 : !emitc.opaque<"std::map<char, int>">, %idx0 : index, %idx1 : i32, %idx2 : !emitc.opaque<"char">) {
  %0 = emitc.subscript %arg0[%idx0, %idx1] : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
  %1 = emitc.subscript %arg1[%idx0] : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
  %2 = emitc.subscript %arg2[%idx2] : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
  return
}

emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "extern \"C\" {"
emitc.verbatim "#endif  // __cplusplus"

emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "}  // extern \"C\""
emitc.verbatim "#endif  // __cplusplus"

emitc.verbatim "typedef int32_t i32;"
emitc.verbatim "typedef float f32;"

// The value is not interpreted as format string if there are no operands.
emitc.verbatim "{} {  }"

func.func @test_verbatim(%arg0 : !emitc.ptr<i32>, %arg1 : i32, %arg2: !emitc.array<3x!emitc.ptr<i32>>) {
  %a = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>

  // Check that the lvalue type can be used by verbatim.
  emitc.verbatim "++{};" args %a : !emitc.lvalue<i32>

  // Check that the array type can be used by verbatim.
  emitc.verbatim "*{}[0] = 1;" args %arg2 : !emitc.array<3x!emitc.ptr<i32>>

  emitc.verbatim "{} + {};" args %arg0, %arg1 : !emitc.ptr<i32>, i32

  // Check there is no ambiguity whether %b is the argument to the emitc.verbatim op.
  emitc.verbatim "b"
  %b = "emitc.constant"(){value = 42 : i32} : () -> i32

  return
}

emitc.global @uninit : i32
emitc.global @myglobal_int : i32 = 4
emitc.global extern @external_linkage : i32
emitc.global static @internal_linkage : i32
emitc.global @myglobal : !emitc.array<2xf32> = dense<4.000000e+00>
emitc.global const @myconstant : !emitc.array<2xi16> = dense<2>

func.func @use_global(%i: index) -> f32 {
  %0 = emitc.get_global @myglobal : !emitc.array<2xf32>
  %1 = emitc.subscript %0[%i] : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
  %2 = emitc.load %1 : <f32>
  return %2 : f32
}

func.func @assign_global(%arg0 : i32) {
  %0 = emitc.get_global @myglobal_int : !emitc.lvalue<i32>
  emitc.assign %arg0 : i32 to %0 : !emitc.lvalue<i32>
  return
}

func.func @member_access(%arg0: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg1: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg2: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) {
  %0 = "emitc.member" (%arg0) {member = "a"} : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
  %1 = "emitc.member" (%arg0) {member = "b"} : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
  %2 = "emitc.member_of_ptr" (%arg1) {member = "a"} : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
  %3 = "emitc.member_of_ptr" (%arg1) {member = "b"} : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
  %4 = "emitc.member_of_ptr" (%arg2) {member = "a"} : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
  %5 = "emitc.member_of_ptr" (%arg2) {member = "b"} : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
  %6 = emitc.load %arg0 : !emitc.lvalue<!emitc.opaque<"mystruct">>
  %7 = "emitc.member" (%6) {member = "a"} : (!emitc.opaque<"mystruct">) -> i32
  return
}

func.func @switch() {
  %0 = "emitc.constant"(){value = 1 : index} : () -> !emitc.ptrdiff_t

  emitc.switch %0 : !emitc.ptrdiff_t
  case 1 {
    %1 = emitc.call_opaque "func_b" () : () -> i32
    emitc.yield
  }
  case 2 {
    %2 = emitc.call_opaque "func_a" () : () -> i32
    emitc.yield
  }
  default {
    %3 = "emitc.constant"(){value = 42.0 : f32} : () -> f32
    emitc.call_opaque "func2" (%3) : (f32) -> ()
  }

  return 
}

emitc.class final @finalClass {
  emitc.field @fieldName0 : !emitc.array<1xf32>
  emitc.field @fieldName1 : !emitc.array<1xf32>
  emitc.func @execute() {
    %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
    %1 = get_field @fieldName0 : !emitc.array<1xf32>
    %2 = get_field @fieldName1 : !emitc.array<1xf32>
    %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
    return
  }
}

func.func @do(%arg0 : !emitc.ptr<i32>) {
  %1 = emitc.literal "1" : i32
  %2 = emitc.literal "2" : i32
  %3 = emitc.literal "3" : i32

  emitc.do {
    emitc.verbatim "printf(\"%d\", *{});" args %arg0 : !emitc.ptr<i32>
  } while {
    %r = emitc.expression %1, %2, %3 : (i32, i32, i32) -> i1 {
      %add = emitc.add %1, %2 : (i32, i32) -> i32
      %cmp = emitc.cmp eq, %add, %3 : (i32, i32) -> i1
      emitc.yield %cmp : i1
    }
    
    emitc.yield %r : i1
  }

  return
}

func.func @address_of(%arg0: !emitc.lvalue<i32>) {
  %1 = emitc.address_of %arg0 : !emitc.lvalue<i32>
  return
}

func.func @dereference(%arg0: !emitc.ptr<i32>) {
  %1 = emitc.dereference %arg0 : !emitc.ptr<i32>
  return
}
"##,
            custom: r##"module {
  emitc.include <"test.h">
  emitc.include "test.h"
  func.func @f(%arg0: i32, %arg1: !emitc.opaque<"int32_t">) {
    %0 = emitc.call_opaque "blah"()  : () -> i64
    emitc.call_opaque "foo"(%0) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index]}> : (i64) -> ()
    return
  }
  emitc.declare_func @func
  emitc.func @func(%arg0: i32) {
    call_opaque "foo"(%arg0)  : (i32) -> ()
    return
  }
  emitc.func @return_i32() -> i32 attributes {specifiers = ["static", "inline"]} {
    %0 = call_opaque "foo"()  : () -> i32
    return %0 : i32
  }
  emitc.func @call() -> i32 {
    %0 = call @return_i32() : () -> i32
    return %0 : i32
  }
  emitc.func private @extern(i32) attributes {specifiers = ["extern"]}
  func.func @cast(%arg0: i32) {
    %0 = emitc.cast %arg0 : i32 to f32
    return
  }
  func.func @cast_array_to_pointer(%arg0: !emitc.array<3xi32>) {
    %0 = emitc.cast %arg0 : !emitc.array<3xi32> to !emitc.ptr<i32>
    return
  }
  func.func @c() {
    %0 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %2 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %3 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    return
  }
  func.func @add_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">) {
    %0 = emitc.add %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %1 = emitc.add %arg0, %arg2 : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    return
  }
  func.func @bitwise(%arg0: i32, %arg1: i32) {
    %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
    %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
    %2 = emitc.bitwise_not %arg0 : (i32) -> i32
    %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
    %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
    %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @cond(%arg0: i1, %arg1: i32, %arg2: i32) {
    %0 = emitc.conditional %arg0, %arg1, %arg2 : i32
    return
  }
  func.func @div_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.div %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @div_float(%arg0: f32, %arg1: f32) {
    %0 = emitc.div %arg0, %arg1 : (f32, f32) -> f32
    return
  }
  func.func @mul_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @mul_float(%arg0: f32, %arg1: f32) {
    %0 = emitc.mul %arg0, %arg1 : (f32, f32) -> f32
    return
  }
  func.func @rem(%arg0: i32, %arg1: i32) {
    %0 = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">, %arg3: !emitc.ptr<f32>) {
    %0 = emitc.sub %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %1 = emitc.sub %arg0, %arg2 : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %2 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %3 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %4 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    return
  }
  func.func @cmp(%arg0: i32, %arg1: f32, %arg2: i64, %arg3: f64, %arg4: !emitc.opaque<"unsigned">, %arg5: !emitc.opaque<"std::valarray<int>">, %arg6: !emitc.opaque<"custom">) {
    %0 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
    %1 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
    %2 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
    %3 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
    %4 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
    %5 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
    %6 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
    %7 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
    %8 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %9 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %10 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %11 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %12 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %13 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    return
  }
  func.func @logical(%arg0: i32, %arg1: i32) {
    %0 = emitc.logical_and %arg0, %arg1 : i32, i32
    %1 = emitc.logical_not %arg0 : i32
    %2 = emitc.logical_or %arg0, %arg1 : i32, i32
    return
  }
  func.func @unary(%arg0: i32) {
    %0 = emitc.unary_minus %arg0 : (i32) -> i32
    %1 = emitc.unary_plus %arg0 : (i32) -> i32
    return
  }
  func.func @test_if(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_explicit_yield(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_else(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_true"(%arg1)  : (f32) -> i32
    } else {
      %0 = call_opaque "func_false"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_assign(%arg0: f32) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    emitc.assign %arg0 : f32 to %0 : <f32>
    return
  }
  func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
    %0 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %1 = emitc.expression %arg1, %0 : (i32, i32) -> i32 {
      %3 = rem %arg1, %0 : (i32, i32) -> i32
      yield %3 : i32
    }
    %2 = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %1 : (i32, i32, i32, f32, f32, i32) -> i32 {
      %3 = add %arg0, %arg1 : (i32, i32) -> i32
      %4 = call_opaque "bar"(%3, %arg2, %1)  : (i32, i32, i32) -> i32
      %5 = mul %arg3, %arg4 : (f32, f32) -> f32
      %6 = cast %5 : f32 to i32
      %7 = sub %4, %6 : (i32, i32) -> i32
      yield %7 : i32
    }
    return %2 : i32
  }
  func.func @test_expression_multiple_uses(%arg0: i32, %arg1: i32) -> i32 {
    %0 = emitc.expression %arg0, %arg1 : (i32, i32) -> i32 {
      %1 = rem %arg0, %arg1 : (i32, i32) -> i32
      %2 = add %1, %arg0 : (i32, i32) -> i32
      %3 = mul %2, %1 : (i32, i32) -> i32
      yield %3 : i32
    }
    return %0 : i32
  }
  func.func @test_expression_recurring_operands(%arg0: i32, %arg1: i32) -> i32 {
    %0 = emitc.expression %arg0, %arg1, %arg0 : (i32, i32, i32) -> i32 {
    ^bb0(%arg2: i32, %arg3: i32, %arg4: i32):
      %1 = rem %arg2, %arg3 : (i32, i32) -> i32
      %2 = add %1, %arg4 : (i32, i32) -> i32
      %3 = mul %2, %1 : (i32, i32) -> i32
      yield %3 : i32
    }
    return %0 : i32
  }
  func.func @test_for(%arg0: index, %arg1: index, %arg2: index) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = call_opaque "func_const"(%arg3)  : (index) -> i32
    }
    return
  }
  func.func @test_for_explicit_yield(%arg0: index, %arg1: index, %arg2: index) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = call_opaque "func_const"(%arg3)  : (index) -> i32
    }
    return
  }
  func.func @test_for_not_index_induction(%arg0: i16, %arg1: i16, %arg2: i16) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2  : i16 {
      %0 = call_opaque "func_const"(%arg3)  : (i16) -> i32
    }
    return
  }
  func.func @test_subscript(%arg0: !emitc.array<2x3xf32>, %arg1: !emitc.ptr<i32>, %arg2: !emitc.opaque<"std::map<char, int>">, %arg3: index, %arg4: i32, %arg5: !emitc.opaque<"char">) {
    %0 = emitc.subscript %arg0[%arg3, %arg4] : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %1 = emitc.subscript %arg1[%arg3] : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %2 = emitc.subscript %arg2[%arg5] : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    return
  }
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "extern \22C\22 {"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "}  // extern \22C\22"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "typedef int32_t i32;"
  emitc.verbatim "typedef float f32;"
  emitc.verbatim "{} {  }"
  func.func @test_verbatim(%arg0: !emitc.ptr<i32>, %arg1: i32, %arg2: !emitc.array<3x!emitc.ptr<i32>>) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    emitc.verbatim "++{};" args %0 : !emitc.lvalue<i32>
    emitc.verbatim "*{}[0] = 1;" args %arg2 : !emitc.array<3x!emitc.ptr<i32>>
    emitc.verbatim "{} + {};" args %arg0, %arg1 : !emitc.ptr<i32>, i32
    emitc.verbatim "b"
    %1 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    return
  }
  emitc.global @uninit : i32
  emitc.global @myglobal_int : i32 = 4
  emitc.global extern @external_linkage : i32
  emitc.global static @internal_linkage : i32
  emitc.global @myglobal : !emitc.array<2xf32> = dense<4.000000e+00>
  emitc.global const @myconstant : !emitc.array<2xi16> = dense<2>
  func.func @use_global(%arg0: index) -> f32 {
    %0 = emitc.get_global @myglobal : !emitc.array<2xf32>
    %1 = emitc.subscript %0[%arg0] : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %2 = emitc.load %1 : <f32>
    return %2 : f32
  }
  func.func @assign_global(%arg0: i32) {
    %0 = emitc.get_global @myglobal_int : !emitc.lvalue<i32>
    emitc.assign %arg0 : i32 to %0 : <i32>
    return
  }
  func.func @member_access(%arg0: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg1: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg2: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) {
    %0 = "emitc.member"(%arg0) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %1 = "emitc.member"(%arg0) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %2 = "emitc.member_of_ptr"(%arg1) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %3 = "emitc.member_of_ptr"(%arg1) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %4 = "emitc.member_of_ptr"(%arg2) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %5 = "emitc.member_of_ptr"(%arg2) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %6 = emitc.load %arg0 : <!emitc.opaque<"mystruct">>
    %7 = "emitc.member"(%6) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    return
  }
  func.func @switch() {
    %0 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    emitc.switch %0 : !emitc.ptrdiff_t 
    case 1 {
      %1 = call_opaque "func_b"()  : () -> i32
      yield
    }
    case 2 {
      %1 = call_opaque "func_a"()  : () -> i32
      yield
    }
    default {
      %1 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      call_opaque "func2"(%1)  : (f32) -> ()
    }
    return
  }
  emitc.class final @finalClass {
    emitc.field @fieldName0 : !emitc.array<1xf32>
    emitc.field @fieldName1 : !emitc.array<1xf32>
    emitc.func @execute() {
      %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %1 = get_field @fieldName0 : !emitc.array<1xf32>
      %2 = get_field @fieldName1 : !emitc.array<1xf32>
      %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      return
    }
  }
  func.func @do(%arg0: !emitc.ptr<i32>) {
    %0 = emitc.literal "1" : i32
    %1 = emitc.literal "2" : i32
    %2 = emitc.literal "3" : i32
    emitc.do {
      verbatim "printf(\22%d\22, *{});" args %arg0 : !emitc.ptr<i32>
    } while {
      %3 = expression %0, %1, %2 : (i32, i32, i32) -> i1 {
        %4 = add %0, %1 : (i32, i32) -> i32
        %5 = cmp eq, %4, %2 : (i32, i32) -> i1
        yield %5 : i1
      }
      yield %3 : i1
    }
    return
  }
  func.func @address_of(%arg0: !emitc.lvalue<i32>) {
    %0 = emitc.address_of %arg0 : !emitc.lvalue<i32>
    return
  }
  func.func @dereference(%arg0: !emitc.ptr<i32>) {
    %0 = emitc.dereference %arg0 : !emitc.ptr<i32>
    return
  }
}

"##,
            generic: r##""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
  "emitc.include"() <{include = "test.h"}> : () -> ()
  "func.func"() <{function_type = (i32, !emitc.opaque<"int32_t">) -> (), sym_name = "f"}> ({
  ^bb0(%arg100: i32, %arg101: !emitc.opaque<"int32_t">):
    %106 = "emitc.call_opaque"() <{callee = "blah"}> : () -> i64
    "emitc.call_opaque"(%106) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index], callee = "foo"}> : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @func}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), sym_name = "func"}> ({
  ^bb0(%arg99: i32):
    "emitc.call_opaque"(%arg99) <{callee = "foo"}> : (i32) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, specifiers = ["static", "inline"], sym_name = "return_i32"}> ({
    %105 = "emitc.call_opaque"() <{callee = "foo"}> : () -> i32
    "emitc.return"(%105) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, sym_name = "call"}> ({
    %104 = "emitc.call"() <{callee = @return_i32}> : () -> i32
    "emitc.return"(%104) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), specifiers = ["extern"], sym_name = "extern"}> ({
  }) {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg98: i32):
    %103 = "emitc.cast"(%arg98) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "cast_array_to_pointer"}> ({
  ^bb0(%arg97: !emitc.array<3xi32>):
    %102 = "emitc.cast"(%arg97) : (!emitc.array<3xi32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "c"}> ({
    %98 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %99 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %100 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %101 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg95: i32, %arg96: i32):
    %97 = "emitc.add"(%arg95, %arg96) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg92: !emitc.ptr<f32>, %arg93: i32, %arg94: !emitc.opaque<"unsigned int">):
    %95 = "emitc.add"(%arg92, %arg93) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %96 = "emitc.add"(%arg92, %arg94) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg90: i32, %arg91: i32):
    %89 = "emitc.bitwise_and"(%arg90, %arg91) : (i32, i32) -> i32
    %90 = "emitc.bitwise_left_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %91 = "emitc.bitwise_not"(%arg90) : (i32) -> i32
    %92 = "emitc.bitwise_or"(%arg90, %arg91) : (i32, i32) -> i32
    %93 = "emitc.bitwise_right_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %94 = "emitc.bitwise_xor"(%arg90, %arg91) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32, i32) -> (), sym_name = "cond"}> ({
  ^bb0(%arg87: i1, %arg88: i32, %arg89: i32):
    %88 = "emitc.conditional"(%arg87, %arg88, %arg89) : (i1, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg85: i32, %arg86: i32):
    %87 = "emitc.div"(%arg85, %arg86) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "div_float"}> ({
  ^bb0(%arg83: f32, %arg84: f32):
    %86 = "emitc.div"(%arg83, %arg84) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg81: i32, %arg82: i32):
    %85 = "emitc.mul"(%arg81, %arg82) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "mul_float"}> ({
  ^bb0(%arg79: f32, %arg80: f32):
    %84 = "emitc.mul"(%arg79, %arg80) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg77: i32, %arg78: i32):
    %83 = "emitc.rem"(%arg77, %arg78) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg75: i32, %arg76: i32):
    %82 = "emitc.sub"(%arg75, %arg76) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg71: !emitc.ptr<f32>, %arg72: i32, %arg73: !emitc.opaque<"unsigned int">, %arg74: !emitc.ptr<f32>):
    %77 = "emitc.sub"(%arg71, %arg72) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %78 = "emitc.sub"(%arg71, %arg73) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %79 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %80 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %81 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg64: i32, %arg65: f32, %arg66: i64, %arg67: f64, %arg68: !emitc.opaque<"unsigned">, %arg69: !emitc.opaque<"std::valarray<int>">, %arg70: !emitc.opaque<"custom">):
    %63 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %64 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %65 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %66 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %67 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %68 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %69 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %70 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %71 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %72 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %73 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %74 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %75 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %76 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "logical"}> ({
  ^bb0(%arg62: i32, %arg63: i32):
    %60 = "emitc.logical_and"(%arg62, %arg63) : (i32, i32) -> i1
    %61 = "emitc.logical_not"(%arg62) : (i32) -> i1
    %62 = "emitc.logical_or"(%arg62, %arg63) : (i32, i32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg61: i32):
    %58 = "emitc.unary_minus"(%arg61) : (i32) -> i32
    %59 = "emitc.unary_plus"(%arg61) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg59: i1, %arg60: f32):
    "emitc.if"(%arg59) ({
      %57 = "emitc.call_opaque"(%arg60) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_explicit_yield"}> ({
  ^bb0(%arg57: i1, %arg58: f32):
    "emitc.if"(%arg57) ({
      %56 = "emitc.call_opaque"(%arg58) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg55: i1, %arg56: f32):
    "emitc.if"(%arg55) ({
      %55 = "emitc.call_opaque"(%arg56) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %54 = "emitc.call_opaque"(%arg56) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_assign"}> ({
  ^bb0(%arg54: f32):
    %53 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    "emitc.assign"(%53, %arg54) : (!emitc.lvalue<f32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg41: i32, %arg42: i32, %arg43: i32, %arg44: f32, %arg45: f32):
    %44 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %45 = "emitc.expression"(%arg42, %44) ({
    ^bb0(%arg52: i32, %arg53: i32):
      %52 = "emitc.rem"(%arg52, %arg53) : (i32, i32) -> i32
      "emitc.yield"(%52) : (i32) -> ()
    }) : (i32, i32) -> i32
    %46 = "emitc.expression"(%arg41, %arg42, %arg43, %arg44, %arg45, %45) <{do_not_inline}> ({
    ^bb0(%arg46: i32, %arg47: i32, %arg48: i32, %arg49: f32, %arg50: f32, %arg51: i32):
      %47 = "emitc.add"(%arg46, %arg47) : (i32, i32) -> i32
      %48 = "emitc.call_opaque"(%47, %arg48, %arg51) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %49 = "emitc.mul"(%arg49, %arg50) : (f32, f32) -> f32
      %50 = "emitc.cast"(%49) : (f32) -> i32
      %51 = "emitc.sub"(%48, %50) : (i32, i32) -> i32
      "emitc.yield"(%51) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%46) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_multiple_uses"}> ({
  ^bb0(%arg37: i32, %arg38: i32):
    %40 = "emitc.expression"(%arg37, %arg38) ({
    ^bb0(%arg39: i32, %arg40: i32):
      %41 = "emitc.rem"(%arg39, %arg40) : (i32, i32) -> i32
      %42 = "emitc.add"(%41, %arg39) : (i32, i32) -> i32
      %43 = "emitc.mul"(%42, %41) : (i32, i32) -> i32
      "emitc.yield"(%43) : (i32) -> ()
    }) : (i32, i32) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_recurring_operands"}> ({
  ^bb0(%arg32: i32, %arg33: i32):
    %36 = "emitc.expression"(%arg32, %arg33, %arg32) ({
    ^bb0(%arg34: i32, %arg35: i32, %arg36: i32):
      %37 = "emitc.rem"(%arg34, %arg35) : (i32, i32) -> i32
      %38 = "emitc.add"(%37, %arg36) : (i32, i32) -> i32
      %39 = "emitc.mul"(%38, %37) : (i32, i32) -> i32
      "emitc.yield"(%39) : (i32) -> ()
    }) : (i32, i32, i32) -> i32
    "func.return"(%36) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg28: index, %arg29: index, %arg30: index):
    "emitc.for"(%arg28, %arg29, %arg30) ({
    ^bb0(%arg31: index):
      %35 = "emitc.call_opaque"(%arg31) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for_explicit_yield"}> ({
  ^bb0(%arg24: index, %arg25: index, %arg26: index):
    "emitc.for"(%arg24, %arg25, %arg26) ({
    ^bb0(%arg27: index):
      %34 = "emitc.call_opaque"(%arg27) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16, i16) -> (), sym_name = "test_for_not_index_induction"}> ({
  ^bb0(%arg20: i16, %arg21: i16, %arg22: i16):
    "emitc.for"(%arg20, %arg21, %arg22) ({
    ^bb0(%arg23: i16):
      %33 = "emitc.call_opaque"(%arg23) <{callee = "func_const"}> : (i16) -> i32
      "emitc.yield"() : () -> ()
    }) : (i16, i16, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<2x3xf32>, !emitc.ptr<i32>, !emitc.opaque<"std::map<char, int>">, index, i32, !emitc.opaque<"char">) -> (), sym_name = "test_subscript"}> ({
  ^bb0(%arg14: !emitc.array<2x3xf32>, %arg15: !emitc.ptr<i32>, %arg16: !emitc.opaque<"std::map<char, int>">, %arg17: index, %arg18: i32, %arg19: !emitc.opaque<"char">):
    %30 = "emitc.subscript"(%arg14, %arg17, %arg18) : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %31 = "emitc.subscript"(%arg15, %arg17) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %32 = "emitc.subscript"(%arg16, %arg19) : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.verbatim"() <{value = "{} {  }"}> : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>, i32, !emitc.array<3x!emitc.ptr<i32>>) -> (), sym_name = "test_verbatim"}> ({
  ^bb0(%arg11: !emitc.ptr<i32>, %arg12: i32, %arg13: !emitc.array<3x!emitc.ptr<i32>>):
    %28 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    "emitc.verbatim"(%28) <{value = "++{};"}> : (!emitc.lvalue<i32>) -> ()
    "emitc.verbatim"(%arg13) <{value = "*{}[0] = 1;"}> : (!emitc.array<3x!emitc.ptr<i32>>) -> ()
    "emitc.verbatim"(%arg11, %arg12) <{value = "{} + {};"}> : (!emitc.ptr<i32>, i32) -> ()
    "emitc.verbatim"() <{value = "b"}> : () -> ()
    %29 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = 4 : i32, sym_name = "myglobal_int", type = i32}> : () -> ()
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
  "emitc.global"() <{static_specifier, sym_name = "internal_linkage", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = dense<4.000000e+00> : tensor<2xf32>, sym_name = "myglobal", type = !emitc.array<2xf32>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<2> : tensor<2xi16>, sym_name = "myconstant", type = !emitc.array<2xi16>}> : () -> ()
  "func.func"() <{function_type = (index) -> f32, sym_name = "use_global"}> ({
  ^bb0(%arg10: index):
    %25 = "emitc.get_global"() <{name = @myglobal}> : () -> !emitc.array<2xf32>
    %26 = "emitc.subscript"(%25, %arg10) : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %27 = "emitc.load"(%26) : (!emitc.lvalue<f32>) -> f32
    "func.return"(%27) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "assign_global"}> ({
  ^bb0(%arg9: i32):
    %24 = "emitc.get_global"() <{name = @myglobal_int}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%24, %arg9) : (!emitc.lvalue<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<!emitc.opaque<"mystruct">>, !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> (), sym_name = "member_access"}> ({
  ^bb0(%arg6: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg7: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg8: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>):
    %16 = "emitc.member"(%arg6) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %17 = "emitc.member"(%arg6) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %18 = "emitc.member_of_ptr"(%arg7) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %19 = "emitc.member_of_ptr"(%arg7) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %20 = "emitc.member_of_ptr"(%arg8) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %21 = "emitc.member_of_ptr"(%arg8) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %22 = "emitc.load"(%arg6) : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.opaque<"mystruct">
    %23 = "emitc.member"(%22) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "switch"}> ({
    %12 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    "emitc.switch"(%12) <{cases = array<i64: 1, 2>}> ({
      %15 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "emitc.call_opaque"(%15) <{callee = "func2"}> : (f32) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %14 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
      "emitc.yield"() : () -> ()
    }, {
      %13 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
      "emitc.yield"() : () -> ()
    }) : (!emitc.ptrdiff_t) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %8 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %9 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %10 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %11 = "emitc.subscript"(%9, %8) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "do"}> ({
  ^bb0(%arg2: !emitc.ptr<i32>):
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    %3 = "emitc.literal"() <{value = "2"}> : () -> i32
    %4 = "emitc.literal"() <{value = "3"}> : () -> i32
    "emitc.do"() ({
      "emitc.verbatim"(%arg2) <{value = "printf(\22%d\22, *{});"}> : (!emitc.ptr<i32>) -> ()
    }, {
      %5 = "emitc.expression"(%2, %3, %4) ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        %6 = "emitc.add"(%arg3, %arg4) : (i32, i32) -> i32
        %7 = "emitc.cmp"(%6, %arg5) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%7) : (i1) -> ()
      }) : (i32, i32, i32) -> i1
      "emitc.yield"(%5) : (i1) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<i32>) -> (), sym_name = "address_of"}> ({
  ^bb0(%arg1: !emitc.lvalue<i32>):
    %1 = "emitc.address_of"(%arg1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
        }
        accept emitc_dialect_cover_1 {
            input: r#"func.func @emitc_call_opaque() {
  %0 = emitc.call_opaque "func_a" () : () -> i32
  %1 = emitc.call_opaque "func_b" () : () -> i32
  return
}
// CPP-DEFAULT: void emitc_call_opaque() {
// CPP-DEFAULT-NEXT: int32_t [[V0:[^ ]*]] = func_a();
// CPP-DEFAULT-NEXT: int32_t [[V1:[^ ]*]] = func_b();

// CPP-DECLTOP: void emitc_call_opaque() {
// CPP-DECLTOP-NEXT: int32_t [[V0:[^ ]*]];
// CPP-DECLTOP-NEXT: int32_t [[V1:[^ ]*]];
// CPP-DECLTOP-NEXT: [[V0:]] = func_a();
// CPP-DECLTOP-NEXT: [[V1:]] = func_b();


func.func @emitc_call_opaque_two_results() {
  %0 = "emitc.constant"() <{value = 0 : index}> : () -> index
  %1:2 = emitc.call_opaque "two_results" () : () -> (i32, i32)
  return
}
// CPP-DEFAULT: void emitc_call_opaque_two_results() {
// CPP-DEFAULT-NEXT: size_t [[V1:[^ ]*]] = 0;
// CPP-DEFAULT-NEXT: int32_t [[V2:[^ ]*]];
// CPP-DEFAULT-NEXT: int32_t [[V3:[^ ]*]];
// CPP-DEFAULT-NEXT: std::tie([[V2]], [[V3]]) = two_results();

// CPP-DECLTOP: void emitc_call_opaque_two_results() {
// CPP-DECLTOP-NEXT: size_t [[V1:[^ ]*]];
// CPP-DECLTOP-NEXT: int32_t [[V2:[^ ]*]];
// CPP-DECLTOP-NEXT: int32_t [[V3:[^ ]*]];
// CPP-DECLTOP-NEXT: [[V1]] = 0;
// CPP-DECLTOP-NEXT: std::tie([[V2]], [[V3]]) = two_results();

func.func @emitc_call_opaque_lvalue_arg() {
  %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
  emitc.call_opaque "func_out" (%0) : (!emitc.lvalue<i32>) -> ()
  return
}
// CPP-DEFAULT: void emitc_call_opaque_lvalue_arg() {
// CPP-DEFAULT-NEXT: int32_t [[V0:[^ ]*]];
// CPP-DEFAULT-NEXT: func_out([[V0]]);

func.func @emitc_member_call(%arg0 : !emitc.opaque<"MyClass">, %arg1 : !emitc.ptr<!emitc.opaque<"MyClass">> ) {
  %0 = emitc.member_call_opaque %arg0 "method" () : !emitc.opaque<"MyClass">, () -> i32
  %1 = emitc.member_call_opaque %arg1 "ptr_method" () : !emitc.ptr<!emitc.opaque<"MyClass">>, () -> i32
  return
}
// CPP-DEFAULT: void emitc_member_call(MyClass [[V0:[^ ]*]], MyClass* [[V1:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V2:[^ ]*]] = [[V0]].method();
// CPP-DEFAULT-NEXT: int32_t [[V3:[^ ]*]] = [[V1]]->ptr_method();

func.func @emitc_member_call_args(%arg0 : !emitc.opaque<"MyClass">, %arg1 : i32) {
  %0 = emitc.member_call_opaque %arg0 "method" (%arg1) : !emitc.opaque<"MyClass">, (i32) -> i32
  return
}
// CPP-DEFAULT: void emitc_member_call_args(MyClass [[V0:[^ ]*]], int32_t [[V1:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V2:[^ ]*]] = [[V0]].method([[V1]]);

func.func @emitc_member_call_args_reorder(%arg0 : !emitc.opaque<"MyClass">, %arg1 : i32, %arg2 : i32) {
  %0 = emitc.member_call_opaque %arg0 "method" (%arg1, %arg2) {args = [1 : index, 0 : index]} : !emitc.opaque<"MyClass">, (i32, i32) -> i32
  return
}
// CPP-DEFAULT: void emitc_member_call_args_reorder(MyClass [[V0:[^ ]*]], int32_t [[V1:[^ ]*]], int32_t [[V2:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V3:[^ ]*]] = [[V0]].method([[V2]], [[V1]]);

func.func @emitc_member_call_template_args(%arg0 : !emitc.opaque<"MyClass">) {
  %0 = emitc.member_call_opaque %arg0 "method" () {template_args = [i32]} : !emitc.opaque<"MyClass">, () -> i32
  return
}
// CPP-DEFAULT: void emitc_member_call_template_args(MyClass [[V0:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V1:[^ ]*]] = [[V0]].method<int32_t>();

func.func @emitc_member_call_lvalue_arg(%arg0 : !emitc.opaque<"MyClass">) {
  %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
  emitc.member_call_opaque %arg0 "method" (%0) : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> ()
  return
}
// CPP-DEFAULT: void emitc_member_call_lvalue_arg(MyClass [[V0:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V1:[^ ]*]];
// CPP-DEFAULT-NEXT: [[V0]].method([[V1]]);
"#,
            custom: r#"module {
  func.func @emitc_call_opaque() {
    %0 = emitc.call_opaque "func_a"()  : () -> i32
    %1 = emitc.call_opaque "func_b"()  : () -> i32
    return
  }
  func.func @emitc_call_opaque_two_results() {
    %0 = "emitc.constant"() <{value = 0 : index}> : () -> index
    %1:2 = emitc.call_opaque "two_results"()  : () -> (i32, i32)
    return
  }
  func.func @emitc_call_opaque_lvalue_arg() {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    emitc.call_opaque "func_out"(%0)  : (!emitc.lvalue<i32>) -> ()
    return
  }
  func.func @emitc_member_call(%arg0: !emitc.opaque<"MyClass">, %arg1: !emitc.ptr<!emitc.opaque<"MyClass">>) {
    %0 = emitc.member_call_opaque %arg0 "method"()  : !emitc.opaque<"MyClass">, () -> i32
    %1 = emitc.member_call_opaque %arg1 "ptr_method"()  : !emitc.ptr<!emitc.opaque<"MyClass">>, () -> i32
    return
  }
  func.func @emitc_member_call_args(%arg0: !emitc.opaque<"MyClass">, %arg1: i32) {
    %0 = emitc.member_call_opaque %arg0 "method"(%arg1)  : !emitc.opaque<"MyClass">, (i32) -> i32
    return
  }
  func.func @emitc_member_call_args_reorder(%arg0: !emitc.opaque<"MyClass">, %arg1: i32, %arg2: i32) {
    %0 = emitc.member_call_opaque %arg0 "method"(%arg1, %arg2) <{args = [1 : index, 0 : index]}> : !emitc.opaque<"MyClass">, (i32, i32) -> i32
    return
  }
  func.func @emitc_member_call_template_args(%arg0: !emitc.opaque<"MyClass">) {
    %0 = emitc.member_call_opaque %arg0 "method"() <{template_args = [i32]}> : !emitc.opaque<"MyClass">, () -> i32
    return
  }
  func.func @emitc_member_call_lvalue_arg(%arg0: !emitc.opaque<"MyClass">) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    emitc.member_call_opaque %arg0 "method"(%0)  : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "emitc_call_opaque"}> ({
    %9 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
    %10 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "emitc_call_opaque_two_results"}> ({
    %7 = "emitc.constant"() <{value = 0 : index}> : () -> index
    %8:2 = "emitc.call_opaque"() <{callee = "two_results"}> : () -> (i32, i32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "emitc_call_opaque_lvalue_arg"}> ({
    %6 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.call_opaque"(%6) <{callee = "func_out"}> : (!emitc.lvalue<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, !emitc.ptr<!emitc.opaque<"MyClass">>) -> (), sym_name = "emitc_member_call"}> ({
  ^bb0(%arg7: !emitc.opaque<"MyClass">, %arg8: !emitc.ptr<!emitc.opaque<"MyClass">>):
    %4 = "emitc.member_call_opaque"(%arg7) <{callee = "method"}> : (!emitc.opaque<"MyClass">) -> i32
    %5 = "emitc.member_call_opaque"(%arg8) <{callee = "ptr_method"}> : (!emitc.ptr<!emitc.opaque<"MyClass">>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, i32) -> (), sym_name = "emitc_member_call_args"}> ({
  ^bb0(%arg5: !emitc.opaque<"MyClass">, %arg6: i32):
    %3 = "emitc.member_call_opaque"(%arg5, %arg6) <{callee = "method"}> : (!emitc.opaque<"MyClass">, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, i32, i32) -> (), sym_name = "emitc_member_call_args_reorder"}> ({
  ^bb0(%arg2: !emitc.opaque<"MyClass">, %arg3: i32, %arg4: i32):
    %2 = "emitc.member_call_opaque"(%arg2, %arg3, %arg4) <{args = [1 : index, 0 : index], callee = "method"}> : (!emitc.opaque<"MyClass">, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">) -> (), sym_name = "emitc_member_call_template_args"}> ({
  ^bb0(%arg1: !emitc.opaque<"MyClass">):
    %1 = "emitc.member_call_opaque"(%arg1) <{callee = "method", template_args = [i32]}> : (!emitc.opaque<"MyClass">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">) -> (), sym_name = "emitc_member_call_lvalue_arg"}> ({
  ^bb0(%arg0: !emitc.opaque<"MyClass">):
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.member_call_opaque"(%arg0, %0) <{callee = "method"}> : (!emitc.opaque<"MyClass">, !emitc.lvalue<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_dialect_cover_2 {
            input: r#"// NO-FILTER-NOT: func_one
// NO-FILTER-NOT: func_two

// NON-EXISTING-NOT: func_one
// NON-EXISTING-NOT: func_two

// FILE-ONE: func_one
// FILE-ONE-NOT: func_two

// FILE-TWO-NOT: func_one
// FILE-TWO: func_two

emitc.file "file_one" {
  emitc.func @func_one(%arg: f32) {
    emitc.return
  }
}

emitc.file "file_two" {
  emitc.func @func_two(%arg: f32) {
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.file "file_one" {
    func @func_one(%arg0: f32) {
      return
    }
  }
  emitc.file "file_two" {
    func @func_two(%arg0: f32) {
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.file"() <{id = "file_one"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_one"}> ({
    ^bb0(%arg1: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "emitc.file"() <{id = "file_two"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_two"}> ({
    ^bb0(%arg0: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify emitc_rule_cover_0 {
            input: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32, i32) -> i32, sym_name = "lvalue_variables"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.mul"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.address_of"(%1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "emitc.call"(%2) <{callee = @zero}> : (!emitc.ptr<i32>) -> ()
    %3 = "emitc.load"(%1) : (!emitc.lvalue<i32>) -> i32
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (!emitc.ptr<i32>) -> (), specifiers = ["extern"], sym_name = "zero"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()"#,
        }
        reject_verify emitc_rule_cover_1 {
            input: r##""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
  "emitc.include"() <{include = "test.h"}> : () -> ()
  "func.func"() <{function_type = (i32, !emitc.opaque<"int32_t">) -> (), sym_name = "f"}> ({
  ^bb0(%arg100: i32, %arg101: !emitc.opaque<"int32_t">):
    %106 = "emitc.call_opaque"() <{callee = "blah"}> : () -> i64
    "emitc.call_opaque"(%106) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index], callee = "foo"}> : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @func}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), sym_name = "func"}> ({
  ^bb0(%arg99: i32):
    "emitc.call_opaque"(%arg99) <{callee = "foo"}> : (i32) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, specifiers = ["static", "inline"], sym_name = "return_i32"}> ({
    %105 = "emitc.call_opaque"() <{callee = "foo"}> : () -> i32
    "emitc.return"(%105) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, sym_name = "call"}> ({
    %104 = "emitc.call"() <{callee = @return_i32}> : () -> i32
    "emitc.return"(%104) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), specifiers = ["extern"], sym_name = "extern"}> ({
  }) {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg98: i32):
    %103 = "emitc.cast"(%arg98) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "cast_array_to_pointer"}> ({
  ^bb0(%arg97: !emitc.array<3xi32>):
    %102 = "emitc.cast"(%arg97) : (!emitc.array<3xi32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "c"}> ({
    %98 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %99 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %100 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %101 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg95: i32, %arg96: i32):
    %97 = "emitc.add"(%arg95, %arg96) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg92: !emitc.ptr<f32>, %arg93: i32, %arg94: !emitc.opaque<"unsigned int">):
    %95 = "emitc.add"(%arg92, %arg93) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %96 = "emitc.add"(%arg92, %arg94) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg90: i32, %arg91: i32):
    %89 = "emitc.bitwise_and"(%arg90, %arg91) : (i32, i32) -> i32
    %90 = "emitc.bitwise_left_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %91 = "emitc.bitwise_not"(%arg90) : (i32) -> i32
    %92 = "emitc.bitwise_or"(%arg90, %arg91) : (i32, i32) -> i32
    %93 = "emitc.bitwise_right_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %94 = "emitc.bitwise_xor"(%arg90, %arg91) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32, i32) -> (), sym_name = "cond"}> ({
  ^bb0(%arg87: i1, %arg88: i32, %arg89: i32):
    %88 = "emitc.conditional"(%arg87, %arg88, %arg89) : (i1, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg85: i32, %arg86: i32):
    %87 = "emitc.div"(%arg85, %arg86) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "div_float"}> ({
  ^bb0(%arg83: f32, %arg84: f32):
    %86 = "emitc.div"(%arg83, %arg84) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg81: i32, %arg82: i32):
    %85 = "emitc.mul"(%arg81, %arg82) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "mul_float"}> ({
  ^bb0(%arg79: f32, %arg80: f32):
    %84 = "emitc.mul"(%arg79, %arg80) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg77: i32, %arg78: i32):
    %83 = "emitc.rem"(%arg77, %arg78) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg75: i32, %arg76: i32):
    %82 = "emitc.sub"(%arg75, %arg76) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg71: !emitc.ptr<f32>, %arg72: i32, %arg73: !emitc.opaque<"unsigned int">, %arg74: !emitc.ptr<f32>):
    %77 = "emitc.sub"(%arg71, %arg72) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %78 = "emitc.sub"(%arg71, %arg73) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %79 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %80 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %81 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg64: i32, %arg65: f32, %arg66: i64, %arg67: f64, %arg68: !emitc.opaque<"unsigned">, %arg69: !emitc.opaque<"std::valarray<int>">, %arg70: !emitc.opaque<"custom">):
    %63 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %64 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %65 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %66 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %67 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %68 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %69 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %70 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %71 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %72 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %73 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %74 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %75 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %76 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "logical"}> ({
  ^bb0(%arg62: i32, %arg63: i32):
    %60 = "emitc.logical_and"(%arg62, %arg63) : (i32, i32) -> i1
    %61 = "emitc.logical_not"(%arg62) : (i32) -> i1
    %62 = "emitc.logical_or"(%arg62, %arg63) : (i32, i32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg61: i32):
    %58 = "emitc.unary_minus"(%arg61) : (i32) -> i32
    %59 = "emitc.unary_plus"(%arg61) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg59: i1, %arg60: f32):
    "emitc.if"(%arg59) ({
      %57 = "emitc.call_opaque"(%arg60) <{callee = "func_const"}> : (f32) -> i32
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_explicit_yield"}> ({
  ^bb0(%arg57: i1, %arg58: f32):
    "emitc.if"(%arg57) ({
      %56 = "emitc.call_opaque"(%arg58) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg55: i1, %arg56: f32):
    "emitc.if"(%arg55) ({
      %55 = "emitc.call_opaque"(%arg56) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %54 = "emitc.call_opaque"(%arg56) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_assign"}> ({
  ^bb0(%arg54: f32):
    %53 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    "emitc.assign"(%53, %arg54) : (!emitc.lvalue<f32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg41: i32, %arg42: i32, %arg43: i32, %arg44: f32, %arg45: f32):
    %44 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %45 = "emitc.expression"(%arg42, %44) ({
    ^bb0(%arg52: i32, %arg53: i32):
      %52 = "emitc.rem"(%arg52, %arg53) : (i32, i32) -> i32
      "emitc.yield"(%52) : (i32) -> ()
    }) : (i32, i32) -> i32
    %46 = "emitc.expression"(%arg41, %arg42, %arg43, %arg44, %arg45, %45) <{do_not_inline}> ({
    ^bb0(%arg46: i32, %arg47: i32, %arg48: i32, %arg49: f32, %arg50: f32, %arg51: i32):
      %47 = "emitc.add"(%arg46, %arg47) : (i32, i32) -> i32
      %48 = "emitc.call_opaque"(%47, %arg48, %arg51) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %49 = "emitc.mul"(%arg49, %arg50) : (f32, f32) -> f32
      %50 = "emitc.cast"(%49) : (f32) -> i32
      %51 = "emitc.sub"(%48, %50) : (i32, i32) -> i32
      "emitc.yield"(%51) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%46) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_multiple_uses"}> ({
  ^bb0(%arg37: i32, %arg38: i32):
    %40 = "emitc.expression"(%arg37, %arg38) ({
    ^bb0(%arg39: i32, %arg40: i32):
      %41 = "emitc.rem"(%arg39, %arg40) : (i32, i32) -> i32
      %42 = "emitc.add"(%41, %arg39) : (i32, i32) -> i32
      %43 = "emitc.mul"(%42, %41) : (i32, i32) -> i32
      "emitc.yield"(%43) : (i32) -> ()
    }) : (i32, i32) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_recurring_operands"}> ({
  ^bb0(%arg32: i32, %arg33: i32):
    %36 = "emitc.expression"(%arg32, %arg33, %arg32) ({
    ^bb0(%arg34: i32, %arg35: i32, %arg36: i32):
      %37 = "emitc.rem"(%arg34, %arg35) : (i32, i32) -> i32
      %38 = "emitc.add"(%37, %arg36) : (i32, i32) -> i32
      %39 = "emitc.mul"(%38, %37) : (i32, i32) -> i32
      "emitc.yield"(%39) : (i32) -> ()
    }) : (i32, i32, i32) -> i32
    "func.return"(%36) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg28: index, %arg29: index, %arg30: index):
    "emitc.for"(%arg28, %arg29, %arg30) ({
    ^bb0(%arg31: index):
      %35 = "emitc.call_opaque"(%arg31) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for_explicit_yield"}> ({
  ^bb0(%arg24: index, %arg25: index, %arg26: index):
    "emitc.for"(%arg24, %arg25, %arg26) ({
    ^bb0(%arg27: index):
      %34 = "emitc.call_opaque"(%arg27) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16, i16) -> (), sym_name = "test_for_not_index_induction"}> ({
  ^bb0(%arg20: i16, %arg21: i16, %arg22: i16):
    "emitc.for"(%arg20, %arg21, %arg22) ({
    ^bb0(%arg23: i16):
      %33 = "emitc.call_opaque"(%arg23) <{callee = "func_const"}> : (i16) -> i32
      "emitc.yield"() : () -> ()
    }) : (i16, i16, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<2x3xf32>, !emitc.ptr<i32>, !emitc.opaque<"std::map<char, int>">, index, i32, !emitc.opaque<"char">) -> (), sym_name = "test_subscript"}> ({
  ^bb0(%arg14: !emitc.array<2x3xf32>, %arg15: !emitc.ptr<i32>, %arg16: !emitc.opaque<"std::map<char, int>">, %arg17: index, %arg18: i32, %arg19: !emitc.opaque<"char">):
    %30 = "emitc.subscript"(%arg14, %arg17, %arg18) : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %31 = "emitc.subscript"(%arg15, %arg17) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %32 = "emitc.subscript"(%arg16, %arg19) : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.verbatim"() <{value = "{} {  }"}> : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>, i32, !emitc.array<3x!emitc.ptr<i32>>) -> (), sym_name = "test_verbatim"}> ({
  ^bb0(%arg11: !emitc.ptr<i32>, %arg12: i32, %arg13: !emitc.array<3x!emitc.ptr<i32>>):
    %28 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    "emitc.verbatim"(%28) <{value = "++{};"}> : (!emitc.lvalue<i32>) -> ()
    "emitc.verbatim"(%arg13) <{value = "*{}[0] = 1;"}> : (!emitc.array<3x!emitc.ptr<i32>>) -> ()
    "emitc.verbatim"(%arg11, %arg12) <{value = "{} + {};"}> : (!emitc.ptr<i32>, i32) -> ()
    "emitc.verbatim"() <{value = "b"}> : () -> ()
    %29 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = 4 : i32, sym_name = "myglobal_int", type = i32}> : () -> ()
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
  "emitc.global"() <{static_specifier, sym_name = "internal_linkage", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = dense<4.000000e+00> : tensor<2xf32>, sym_name = "myglobal", type = !emitc.array<2xf32>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<2> : tensor<2xi16>, sym_name = "myconstant", type = !emitc.array<2xi16>}> : () -> ()
  "func.func"() <{function_type = (index) -> f32, sym_name = "use_global"}> ({
  ^bb0(%arg10: index):
    %25 = "emitc.get_global"() <{name = @myglobal}> : () -> !emitc.array<2xf32>
    %26 = "emitc.subscript"(%25, %arg10) : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %27 = "emitc.load"(%26) : (!emitc.lvalue<f32>) -> f32
    "func.return"(%27) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "assign_global"}> ({
  ^bb0(%arg9: i32):
    %24 = "emitc.get_global"() <{name = @myglobal_int}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%24, %arg9) : (!emitc.lvalue<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<!emitc.opaque<"mystruct">>, !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> (), sym_name = "member_access"}> ({
  ^bb0(%arg6: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg7: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg8: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>):
    %16 = "emitc.member"(%arg6) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %17 = "emitc.member"(%arg6) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %18 = "emitc.member_of_ptr"(%arg7) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %19 = "emitc.member_of_ptr"(%arg7) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %20 = "emitc.member_of_ptr"(%arg8) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %21 = "emitc.member_of_ptr"(%arg8) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %22 = "emitc.load"(%arg6) : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.opaque<"mystruct">
    %23 = "emitc.member"(%22) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "switch"}> ({
    %12 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    "emitc.switch"(%12) <{cases = array<i64: 1, 2>}> ({
      %15 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "emitc.call_opaque"(%15) <{callee = "func2"}> : (f32) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %14 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
      "emitc.yield"() : () -> ()
    }, {
      %13 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
      "emitc.yield"() : () -> ()
    }) : (!emitc.ptrdiff_t) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %8 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %9 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %10 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %11 = "emitc.subscript"(%9, %8) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "do"}> ({
  ^bb0(%arg2: !emitc.ptr<i32>):
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    %3 = "emitc.literal"() <{value = "2"}> : () -> i32
    %4 = "emitc.literal"() <{value = "3"}> : () -> i32
    "emitc.do"() ({
      "emitc.verbatim"(%arg2) <{value = "printf(\22%d\22, *{});"}> : (!emitc.ptr<i32>) -> ()
    }, {
      %5 = "emitc.expression"(%2, %3, %4) ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        %6 = "emitc.add"(%arg3, %arg4) : (i32, i32) -> i32
        %7 = "emitc.cmp"(%6, %arg5) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%7) : (i1) -> ()
      }) : (i32, i32, i32) -> i1
      "emitc.yield"(%5) : (i1) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<i32>) -> (), sym_name = "address_of"}> ({
  ^bb0(%arg1: !emitc.lvalue<i32>):
    %1 = "emitc.address_of"(%arg1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
            error: r#"block with no terminator, has %0 = "emitc.call_opaque"(%arg1) <{callee = "func_const"}> : (f32) -> i32"#,
        }
        reject_verify emitc_rule_cover_2 {
            input: r##""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
  "emitc.include"() <{include = "test.h"}> : () -> ()
  "func.func"() <{function_type = (i32, !emitc.opaque<"int32_t">) -> (), sym_name = "f"}> ({
  ^bb0(%arg100: i32, %arg101: !emitc.opaque<"int32_t">):
    %106 = "emitc.call_opaque"() <{callee = "blah"}> : () -> i64
    "emitc.call_opaque"(%106) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index], callee = "foo"}> : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @func}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), sym_name = "func"}> ({
  ^bb0(%arg99: i32):
    "emitc.call_opaque"(%arg99) <{callee = "foo"}> : (i32) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, specifiers = ["static", "inline"], sym_name = "return_i32"}> ({
    %105 = "emitc.call_opaque"() <{callee = "foo"}> : () -> i32
    "emitc.return"(%105) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, sym_name = "call"}> ({
    %104 = "emitc.call"() <{callee = @return_i32}> : () -> i32
    "emitc.return"(%104) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), specifiers = ["extern"], sym_name = "extern"}> ({
  }) {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg98: i32):
    %103 = "emitc.cast"(%arg98) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "cast_array_to_pointer"}> ({
  ^bb0(%arg97: !emitc.array<3xi32>):
    %102 = "emitc.cast"(%arg97) : (!emitc.array<3xi32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "c"}> ({
    %98 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %99 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %100 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %101 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg95: i32, %arg96: i32):
    %97 = "emitc.add"(%arg95, %arg96) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg92: !emitc.ptr<f32>, %arg93: i32, %arg94: !emitc.opaque<"unsigned int">):
    %95 = "emitc.add"(%arg92, %arg93) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %96 = "emitc.add"(%arg92, %arg94) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg90: i32, %arg91: i32):
    %89 = "emitc.bitwise_and"(%arg90, %arg91) : (i32, i32) -> i32
    %90 = "emitc.bitwise_left_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %91 = "emitc.bitwise_not"(%arg90) : (i32) -> i32
    %92 = "emitc.bitwise_or"(%arg90, %arg91) : (i32, i32) -> i32
    %93 = "emitc.bitwise_right_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %94 = "emitc.bitwise_xor"(%arg90, %arg91) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32, i32) -> (), sym_name = "cond"}> ({
  ^bb0(%arg87: i1, %arg88: i32, %arg89: i32):
    %88 = "emitc.conditional"(%arg87, %arg88, %arg89) : (i1, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg85: i32, %arg86: i32):
    %87 = "emitc.div"(%arg85, %arg86) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "div_float"}> ({
  ^bb0(%arg83: f32, %arg84: f32):
    %86 = "emitc.div"(%arg83, %arg84) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg81: i32, %arg82: i32):
    %85 = "emitc.mul"(%arg81, %arg82) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "mul_float"}> ({
  ^bb0(%arg79: f32, %arg80: f32):
    %84 = "emitc.mul"(%arg79, %arg80) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg77: i32, %arg78: i32):
    %83 = "emitc.rem"(%arg77, %arg78) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg75: i32, %arg76: i32):
    %82 = "emitc.sub"(%arg75, %arg76) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg71: !emitc.ptr<f32>, %arg72: i32, %arg73: !emitc.opaque<"unsigned int">, %arg74: !emitc.ptr<f32>):
    %77 = "emitc.sub"(%arg71, %arg72) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %78 = "emitc.sub"(%arg71, %arg73) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %79 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %80 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %81 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg64: i32, %arg65: f32, %arg66: i64, %arg67: f64, %arg68: !emitc.opaque<"unsigned">, %arg69: !emitc.opaque<"std::valarray<int>">, %arg70: !emitc.opaque<"custom">):
    %63 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %64 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %65 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %66 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %67 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %68 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %69 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %70 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %71 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %72 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %73 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %74 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %75 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %76 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "logical"}> ({
  ^bb0(%arg62: i32, %arg63: i32):
    %60 = "emitc.logical_and"(%arg62, %arg63) : (i32, i32) -> i1
    %61 = "emitc.logical_not"(%arg62) : (i32) -> i1
    %62 = "emitc.logical_or"(%arg62, %arg63) : (i32, i32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg61: i32):
    %58 = "emitc.unary_minus"(%arg61) : (i32) -> i32
    %59 = "emitc.unary_plus"(%arg61) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg59: i1, %arg60: f32):
    "emitc.if"(%arg59) ({
      %57 = "emitc.call_opaque"(%arg60) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_explicit_yield"}> ({
  ^bb0(%arg57: i1, %arg58: f32):
    "emitc.if"(%arg57) ({
      %56 = "emitc.call_opaque"(%arg58) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg55: i1, %arg56: f32):
    "emitc.if"(%arg55) ({
      %55 = "emitc.call_opaque"(%arg56) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %54 = "emitc.call_opaque"(%arg56) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_assign"}> ({
  ^bb0(%arg54: f32):
    %53 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    "emitc.assign"(%53, %arg54) : (!emitc.lvalue<f32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg41: i32, %arg42: i32, %arg43: i32, %arg44: f32, %arg45: f32):
    %44 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    "emitc.yield"(%52) : (i32) -> ()
    %45 = "emitc.expression"(%arg42, %44) ({
    ^bb0(%arg52: i32, %arg53: i32):
      %52 = "emitc.rem"(%arg52, %arg53) : (i32, i32) -> i32
    }) : (i32, i32) -> i32
    %46 = "emitc.expression"(%arg41, %arg42, %arg43, %arg44, %arg45, %45) <{do_not_inline}> ({
    ^bb0(%arg46: i32, %arg47: i32, %arg48: i32, %arg49: f32, %arg50: f32, %arg51: i32):
      %47 = "emitc.add"(%arg46, %arg47) : (i32, i32) -> i32
      %48 = "emitc.call_opaque"(%47, %arg48, %arg51) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %49 = "emitc.mul"(%arg49, %arg50) : (f32, f32) -> f32
      %50 = "emitc.cast"(%49) : (f32) -> i32
      %51 = "emitc.sub"(%48, %50) : (i32, i32) -> i32
      "emitc.yield"(%51) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%46) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_multiple_uses"}> ({
  ^bb0(%arg37: i32, %arg38: i32):
    %40 = "emitc.expression"(%arg37, %arg38) ({
    ^bb0(%arg39: i32, %arg40: i32):
      %41 = "emitc.rem"(%arg39, %arg40) : (i32, i32) -> i32
      %42 = "emitc.add"(%41, %arg39) : (i32, i32) -> i32
      %43 = "emitc.mul"(%42, %41) : (i32, i32) -> i32
      "emitc.yield"(%43) : (i32) -> ()
    }) : (i32, i32) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_recurring_operands"}> ({
  ^bb0(%arg32: i32, %arg33: i32):
    %36 = "emitc.expression"(%arg32, %arg33, %arg32) ({
    ^bb0(%arg34: i32, %arg35: i32, %arg36: i32):
      %37 = "emitc.rem"(%arg34, %arg35) : (i32, i32) -> i32
      %38 = "emitc.add"(%37, %arg36) : (i32, i32) -> i32
      %39 = "emitc.mul"(%38, %37) : (i32, i32) -> i32
      "emitc.yield"(%39) : (i32) -> ()
    }) : (i32, i32, i32) -> i32
    "func.return"(%36) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg28: index, %arg29: index, %arg30: index):
    "emitc.for"(%arg28, %arg29, %arg30) ({
    ^bb0(%arg31: index):
      %35 = "emitc.call_opaque"(%arg31) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for_explicit_yield"}> ({
  ^bb0(%arg24: index, %arg25: index, %arg26: index):
    "emitc.for"(%arg24, %arg25, %arg26) ({
    ^bb0(%arg27: index):
      %34 = "emitc.call_opaque"(%arg27) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16, i16) -> (), sym_name = "test_for_not_index_induction"}> ({
  ^bb0(%arg20: i16, %arg21: i16, %arg22: i16):
    "emitc.for"(%arg20, %arg21, %arg22) ({
    ^bb0(%arg23: i16):
      %33 = "emitc.call_opaque"(%arg23) <{callee = "func_const"}> : (i16) -> i32
      "emitc.yield"() : () -> ()
    }) : (i16, i16, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<2x3xf32>, !emitc.ptr<i32>, !emitc.opaque<"std::map<char, int>">, index, i32, !emitc.opaque<"char">) -> (), sym_name = "test_subscript"}> ({
  ^bb0(%arg14: !emitc.array<2x3xf32>, %arg15: !emitc.ptr<i32>, %arg16: !emitc.opaque<"std::map<char, int>">, %arg17: index, %arg18: i32, %arg19: !emitc.opaque<"char">):
    %30 = "emitc.subscript"(%arg14, %arg17, %arg18) : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %31 = "emitc.subscript"(%arg15, %arg17) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %32 = "emitc.subscript"(%arg16, %arg19) : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.verbatim"() <{value = "{} {  }"}> : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>, i32, !emitc.array<3x!emitc.ptr<i32>>) -> (), sym_name = "test_verbatim"}> ({
  ^bb0(%arg11: !emitc.ptr<i32>, %arg12: i32, %arg13: !emitc.array<3x!emitc.ptr<i32>>):
    %28 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    "emitc.verbatim"(%28) <{value = "++{};"}> : (!emitc.lvalue<i32>) -> ()
    "emitc.verbatim"(%arg13) <{value = "*{}[0] = 1;"}> : (!emitc.array<3x!emitc.ptr<i32>>) -> ()
    "emitc.verbatim"(%arg11, %arg12) <{value = "{} + {};"}> : (!emitc.ptr<i32>, i32) -> ()
    "emitc.verbatim"() <{value = "b"}> : () -> ()
    %29 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = 4 : i32, sym_name = "myglobal_int", type = i32}> : () -> ()
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
  "emitc.global"() <{static_specifier, sym_name = "internal_linkage", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = dense<4.000000e+00> : tensor<2xf32>, sym_name = "myglobal", type = !emitc.array<2xf32>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<2> : tensor<2xi16>, sym_name = "myconstant", type = !emitc.array<2xi16>}> : () -> ()
  "func.func"() <{function_type = (index) -> f32, sym_name = "use_global"}> ({
  ^bb0(%arg10: index):
    %25 = "emitc.get_global"() <{name = @myglobal}> : () -> !emitc.array<2xf32>
    %26 = "emitc.subscript"(%25, %arg10) : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %27 = "emitc.load"(%26) : (!emitc.lvalue<f32>) -> f32
    "func.return"(%27) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "assign_global"}> ({
  ^bb0(%arg9: i32):
    %24 = "emitc.get_global"() <{name = @myglobal_int}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%24, %arg9) : (!emitc.lvalue<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<!emitc.opaque<"mystruct">>, !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> (), sym_name = "member_access"}> ({
  ^bb0(%arg6: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg7: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg8: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>):
    %16 = "emitc.member"(%arg6) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %17 = "emitc.member"(%arg6) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %18 = "emitc.member_of_ptr"(%arg7) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %19 = "emitc.member_of_ptr"(%arg7) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %20 = "emitc.member_of_ptr"(%arg8) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %21 = "emitc.member_of_ptr"(%arg8) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %22 = "emitc.load"(%arg6) : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.opaque<"mystruct">
    %23 = "emitc.member"(%22) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "switch"}> ({
    %12 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    "emitc.switch"(%12) <{cases = array<i64: 1, 2>}> ({
      %15 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "emitc.call_opaque"(%15) <{callee = "func2"}> : (f32) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %14 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
      "emitc.yield"() : () -> ()
    }, {
      %13 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
      "emitc.yield"() : () -> ()
    }) : (!emitc.ptrdiff_t) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %8 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %9 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %10 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %11 = "emitc.subscript"(%9, %8) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "do"}> ({
  ^bb0(%arg2: !emitc.ptr<i32>):
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    %3 = "emitc.literal"() <{value = "2"}> : () -> i32
    %4 = "emitc.literal"() <{value = "3"}> : () -> i32
    "emitc.do"() ({
      "emitc.verbatim"(%arg2) <{value = "printf(\22%d\22, *{});"}> : (!emitc.ptr<i32>) -> ()
    }, {
      %5 = "emitc.expression"(%2, %3, %4) ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        %6 = "emitc.add"(%arg3, %arg4) : (i32, i32) -> i32
        %7 = "emitc.cmp"(%6, %arg5) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%7) : (i1) -> ()
      }) : (i32, i32, i32) -> i1
      "emitc.yield"(%5) : (i1) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<i32>) -> (), sym_name = "address_of"}> ({
  ^bb0(%arg1: !emitc.lvalue<i32>):
    %1 = "emitc.address_of"(%arg1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
            error: r#"'emitc.yield' op expects parent op to be one of 'emitc.do, emitc.expression, emitc.for, emitc.if, emitc.switch'"#,
        }
        reject_verify emitc_rule_cover_3 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "emitc.func"() <{function_type = (i32, i32) -> i32, sym_name = "lvalue_variables"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "emitc.mul"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.address_of"(%1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "emitc.call"(%2) <{callee = @zero}> : (!emitc.ptr<i32>) -> ()
    %3 = "emitc.load"(%1) : (!emitc.lvalue<i32>) -> i32
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()
    "emitc.return"(%3) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (!emitc.ptr<i32>) -> (), specifiers = ["extern"], sym_name = "zero"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify emitc_rule_cover_4 {
            input: r##""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
  "emitc.include"() <{include = "test.h"}> : () -> ()
  "func.func"() <{function_type = (i32, !emitc.opaque<"int32_t">) -> (), sym_name = "f"}> ({
  ^bb0(%arg100: i32, %arg101: !emitc.opaque<"int32_t">):
    %106 = "emitc.call_opaque"() <{callee = "blah"}> : () -> i64
    "emitc.call_opaque"(%106) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index], callee = "foo"}> : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @func}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), sym_name = "func"}> ({
  ^bb0(%arg99: i32):
    "emitc.call_opaque"(%arg99) <{callee = "foo"}> : (i32) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, specifiers = ["static", "inline"], sym_name = "return_i32"}> ({
    %105 = "emitc.call_opaque"() <{callee = "foo"}> : () -> i32
    "emitc.return"(%105) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, sym_name = "call"}> ({
    %104 = "emitc.call"() <{callee = @return_i32}> : () -> i32
    "emitc.return"(%104) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), specifiers = ["extern"], sym_name = "extern"}> ({
  }) {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg98: i32):
    %103 = "emitc.cast"(%arg98) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "cast_array_to_pointer"}> ({
  ^bb0(%arg97: !emitc.array<3xi32>):
    %102 = "emitc.cast"(%arg97) : (!emitc.array<3xi32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "c"}> ({
    %98 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %99 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %100 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %101 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg95: i32, %arg96: i32):
    %97 = "emitc.add"(%arg95, %arg96) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg92: !emitc.ptr<f32>, %arg93: i32, %arg94: !emitc.opaque<"unsigned int">):
    %95 = "emitc.add"(%arg92, %arg93) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %96 = "emitc.add"(%arg92, %arg94) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg90: i32, %arg91: i32):
    %89 = "emitc.bitwise_and"(%arg90, %arg91) : (i32, i32) -> i32
    %90 = "emitc.bitwise_left_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %91 = "emitc.bitwise_not"(%arg90) : (i32) -> i32
    %92 = "emitc.bitwise_or"(%arg90, %arg91) : (i32, i32) -> i32
    %93 = "emitc.bitwise_right_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %94 = "emitc.bitwise_xor"(%arg90, %arg91) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32, i32) -> (), sym_name = "cond"}> ({
  ^bb0(%arg87: i1, %arg88: i32, %arg89: i32):
    %88 = "emitc.conditional"(%arg87, %arg88, %arg89) : (i1, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg85: i32, %arg86: i32):
    %87 = "emitc.div"(%arg85, %arg86) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "div_float"}> ({
  ^bb0(%arg83: f32, %arg84: f32):
    %86 = "emitc.div"(%arg83, %arg84) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg81: i32, %arg82: i32):
    %85 = "emitc.mul"(%arg81, %arg82) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "mul_float"}> ({
  ^bb0(%arg79: f32, %arg80: f32):
    %84 = "emitc.mul"(%arg79, %arg80) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg77: i32, %arg78: i32):
    %83 = "emitc.rem"(%arg77, %arg78) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg75: i32, %arg76: i32):
    %82 = "emitc.sub"(%arg75, %arg76) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg71: !emitc.ptr<f32>, %arg72: i32, %arg73: !emitc.opaque<"unsigned int">, %arg74: !emitc.ptr<f32>):
    %77 = "emitc.sub"(%arg71, %arg72) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %78 = "emitc.sub"(%arg71, %arg73) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %79 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %80 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %81 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg64: i32, %arg65: f32, %arg66: i64, %arg67: f64, %arg68: !emitc.opaque<"unsigned">, %arg69: !emitc.opaque<"std::valarray<int>">, %arg70: !emitc.opaque<"custom">):
    %63 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %64 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %65 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %66 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %67 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %68 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %69 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %70 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %71 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %72 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %73 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %74 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %75 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %76 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "logical"}> ({
  ^bb0(%arg62: i32, %arg63: i32):
    %60 = "emitc.logical_and"(%arg62, %arg63) : (i32, i32) -> i1
    %61 = "emitc.logical_not"(%arg62) : (i32) -> i1
    %62 = "emitc.logical_or"(%arg62, %arg63) : (i32, i32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg61: i32):
    %58 = "emitc.unary_minus"(%arg61) : (i32) -> i32
    %59 = "emitc.unary_plus"(%arg61) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg59: i1, %arg60: f32):
    "emitc.if"(%arg59) ({
      %57 = "emitc.call_opaque"(%arg60) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_explicit_yield"}> ({
  ^bb0(%arg57: i1, %arg58: f32):
    "emitc.if"(%arg57) ({
      %56 = "emitc.call_opaque"(%arg58) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg55: i1, %arg56: f32):
    "emitc.if"(%arg55) ({
      %55 = "emitc.call_opaque"(%arg56) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %54 = "emitc.call_opaque"(%arg56) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_assign"}> ({
  ^bb0(%arg54: f32):
    %53 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    "emitc.assign"(%53, %arg54) : (!emitc.lvalue<f32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg41: i32, %arg42: i32, %arg43: i32, %arg44: f32, %arg45: f32):
    %44 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %45 = "emitc.expression"(%arg42, %44) ({
    ^bb0(%arg52: i32, %arg53: i32):
      %52 = "emitc.rem"(%arg52, %arg53) : (i32, i32) -> i32
      "emitc.yield"(%52) : (i32) -> ()
    }) : (i32, i32) -> i32
    %46 = "emitc.expression"(%arg41, %arg42, %arg43, %arg44, %arg45, %45) <{do_not_inline}> ({
    ^bb0(%arg46: i32, %arg47: i32, %arg48: i32, %arg49: f32, %arg50: f32, %arg51: i32):
      %47 = "emitc.add"(%arg46, %arg47) : (i32, i32) -> i32
      %48 = "emitc.call_opaque"(%47, %arg48, %arg51) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %49 = "emitc.mul"(%arg49, %arg50) : (f32, f32) -> f32
      %50 = "emitc.cast"(%49) : (f32) -> i32
      %51 = "emitc.sub"(%48, %50) : (i32, i32) -> i32
      "emitc.yield"(%51) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%46) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_multiple_uses"}> ({
  ^bb0(%arg37: i32, %arg38: i32):
    %40 = "emitc.expression"(%arg37, %arg38) ({
    ^bb0(%arg39: i32, %arg40: i32):
      %41 = "emitc.rem"(%arg39, %arg40) : (i32, i32) -> i32
      %42 = "emitc.add"(%41, %arg39) : (i32, i32) -> i32
      %43 = "emitc.mul"(%42, %41) : (i32, i32) -> i32
      "emitc.yield"(%43) : (i32) -> ()
    }) : (i32, i32) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_recurring_operands"}> ({
  ^bb0(%arg32: i32, %arg33: i32):
    %36 = "emitc.expression"(%arg32, %arg33, %arg32) ({
    ^bb0(%arg34: i32, %arg35: i32, %arg36: i32):
      %37 = "emitc.rem"(%arg34, %arg35) : (i32, i32) -> i32
      %38 = "emitc.add"(%37, %arg36) : (i32, i32) -> i32
      %39 = "emitc.mul"(%38, %37) : (i32, i32) -> i32
      "emitc.yield"(%39) : (i32) -> ()
    }) : (i32, i32, i32) -> i32
    "func.return"(%36) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg28: index, %arg29: index, %arg30: index):
    "emitc.for"(%arg28, %arg29, %arg30) ({
    ^bb0(%arg31: index):
      %35 = "emitc.call_opaque"(%arg31) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for_explicit_yield"}> ({
  ^bb0(%arg24: index, %arg25: index, %arg26: index):
    "emitc.for"(%arg24, %arg25, %arg26) ({
    ^bb0(%arg27: index):
      %34 = "emitc.call_opaque"(%arg27) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16, i16) -> (), sym_name = "test_for_not_index_induction"}> ({
  ^bb0(%arg20: i16, %arg21: i16, %arg22: i16):
    "emitc.for"(%arg20, %arg21, %arg22) ({
    ^bb0(%arg23: i16):
      %33 = "emitc.call_opaque"(%arg23) <{callee = "func_const"}> : (i16) -> i32
      "emitc.yield"() : () -> ()
    }) : (i16, i16, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<2x3xf32>, !emitc.ptr<i32>, !emitc.opaque<"std::map<char, int>">, index, i32, !emitc.opaque<"char">) -> (), sym_name = "test_subscript"}> ({
  ^bb0(%arg14: !emitc.array<2x3xf32>, %arg15: !emitc.ptr<i32>, %arg16: !emitc.opaque<"std::map<char, int>">, %arg17: index, %arg18: i32, %arg19: !emitc.opaque<"char">):
    %30 = "emitc.subscript"(%arg14, %arg17, %arg18) : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %31 = "emitc.subscript"(%arg15, %arg17) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %32 = "emitc.subscript"(%arg16, %arg19) : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.verbatim"() <{value = "{} {  }"}> : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>, i32, !emitc.array<3x!emitc.ptr<i32>>) -> (), sym_name = "test_verbatim"}> ({
  ^bb0(%arg11: !emitc.ptr<i32>, %arg12: i32, %arg13: !emitc.array<3x!emitc.ptr<i32>>):
    %28 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    "emitc.verbatim"(%28) <{value = "++{};"}> : (!emitc.lvalue<i32>) -> ()
    "emitc.verbatim"(%arg13) <{value = "*{}[0] = 1;"}> : (!emitc.array<3x!emitc.ptr<i32>>) -> ()
    "emitc.verbatim"(%arg11, %arg12) <{value = "{} + {};"}> : (!emitc.ptr<i32>, i32) -> ()
    "emitc.verbatim"() <{value = "b"}> : () -> ()
    %29 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = 4 : i32, sym_name = "myglobal_int", type = i32}> : () -> ()
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
  "emitc.global"() <{static_specifier, sym_name = "internal_linkage", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = dense<4.000000e+00> : tensor<2xf32>, sym_name = "myglobal", type = !emitc.array<2xf32>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<2> : tensor<2xi16>, sym_name = "myconstant", type = !emitc.array<2xi16>}> : () -> ()
  "func.func"() <{function_type = (index) -> f32, sym_name = "use_global"}> ({
  ^bb0(%arg10: index):
    %25 = "emitc.get_global"() <{name = @myglobal}> : () -> !emitc.array<2xf32>
    %26 = "emitc.subscript"(%25, %arg10) : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %27 = "emitc.load"(%26) : (!emitc.lvalue<f32>) -> f32
    "func.return"(%27) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "assign_global"}> ({
  ^bb0(%arg9: i32):
    %24 = "emitc.get_global"() <{name = @myglobal_int}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%24, %arg9) : (!emitc.lvalue<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<!emitc.opaque<"mystruct">>, !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> (), sym_name = "member_access"}> ({
  ^bb0(%arg6: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg7: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg8: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>):
    %16 = "emitc.member"(%arg6) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %17 = "emitc.member"(%arg6) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %18 = "emitc.member_of_ptr"(%arg7) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %19 = "emitc.member_of_ptr"(%arg7) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %20 = "emitc.member_of_ptr"(%arg8) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %21 = "emitc.member_of_ptr"(%arg8) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %22 = "emitc.load"(%arg6) : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.opaque<"mystruct">
    %23 = "emitc.member"(%22) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "switch"}> ({
    %12 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    "emitc.switch"(%12) <{cases = array<i64: 1, 2>}> ({
      %15 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "emitc.call_opaque"(%15) <{callee = "func2"}> : (f32) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %14 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
      "emitc.yield"() : () -> ()
    }, {
      %13 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
      "emitc.yield"() : () -> ()
    }) : (!emitc.ptrdiff_t) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %8 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %9 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %10 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %11 = "emitc.subscript"(%9, %8) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "do"}> ({
  ^bb0(%arg2: !emitc.ptr<i32>):
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    %3 = "emitc.literal"() <{value = "2"}> : () -> i32
    %4 = "emitc.literal"() <{value = "3"}> : () -> i32
    "emitc.do"() ({
      "emitc.verbatim"(%arg2) <{value = "printf(\22%d\22, *{});"}> : (!emitc.ptr<i32>) -> ()
    }, {
      %5 = "emitc.expression"(%2, %3, %4) ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        %6 = "emitc.add"(%arg3, %arg4) : (i32, i32) -> i32
        %7 = "emitc.cmp"(%6, %arg5) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%7) : (i1) -> ()
      }) : (i32, i32, i32) -> i1
      "emitc.yield"(%5) : (i1) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<i32>) -> (), sym_name = "address_of"}> ({
  ^bb0(%arg1: !emitc.lvalue<i32>):
    %1 = "emitc.address_of"(%arg1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify emitc_rule_cover_5 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "emitc.file"() <{id = "file_one"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_one"}> ({
    ^bb0(%arg1: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "emitc.file"() <{id = "file_two"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_two"}> ({
    ^bb0(%arg0: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept emitc_types_cover_0 {
            input: r#"emitc.class struct @structClass {
  emitc.field @x : i32
  emitc.field @y : i32
}


// union does not emit a public: section.
"#,
            custom: r#"module {
  emitc.class struct @structClass {
    emitc.field @x : i32
    emitc.field @y : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.class"() <{class_type = 1 : i32, sym_name = "structClass"}> ({
    "emitc.field"() <{sym_name = "x", type = i32}> : () -> ()
    "emitc.field"() <{sym_name = "y", type = i32}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_types_cover_1 {
            input: r#"emitc.class class @structClass {
  emitc.field @x : i32
  emitc.field @y : i32
}


// union does not emit a public: section.
"#,
            custom: r#"module {
  emitc.class @structClass {
    emitc.field @x : i32
    emitc.field @y : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.class"() <{class_type = 0 : i32, sym_name = "structClass"}> ({
    "emitc.field"() <{sym_name = "x", type = i32}> : () -> ()
    "emitc.field"() <{sym_name = "y", type = i32}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitc_rule_cover_6 {
            input: r##"emitc.include <"test.h">
emitc.include "test.h"

func.func @f(%arg0: i32, %f: !emitc.opaque<"int32_t">) {
  %1 = "emitc.call_opaque"() {callee = "blah"} : () -> i64
  emitc.call_opaque "foo" (%1) <{args = [
    0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index
  ]}> : (i64) -> ()
  return
}

emitc.declare_func @func

emitc.func @func(%arg0 : i32) {
  emitc.call_opaque "foo"(%arg0) : (i32) -> ()
  emitc.return
}

emitc.func @return_i32() -> i32 attributes {specifiers = ["static","inline"]} {
  %0 = emitc.call_opaque "foo"(): () -> i32
  emitc.return %0 : i32
}

emitc.func @call() -> i32 {
  %0 = emitc.call @return_i32() : () -> (i32)
  emitc.return %0 : i32
}

emitc.func private @extern(i32) attributes {specifiers = ["extern"]}

func.func @cast(%arg0: i32) {
  %1 = emitc.cast %arg0: i32 to f32
  return
}

func.func @cast_array_to_pointer(%arg0: !emitc.array<3xi32>) {
  %1 = emitc.cast %arg0: !emitc.array<3xi32> to !emitc.ptr<i32>
  return
}

func.func @c() {
  %1 = "emitc.constant"(){value = 42 : i32} : () -> i32
  %2 = "emitc.constant"(){value = 42 : index} : () -> !emitc.size_t
  %3 = "emitc.constant"(){value = 42 : index} : () -> !emitc.ssize_t
  %4 = "emitc.constant"(){value = 42 : index} : () -> !emitc.ptrdiff_t
  return
}

func.func @add_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">) {
  %1 = "emitc.add" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  %2 = "emitc.add" (%arg0, %arg2) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
  return
}

func.func @bitwise(%arg0: i32, %arg1: i32) -> () {
  %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
  %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
  %2 = emitc.bitwise_not %arg0 : (i32) -> i32
  %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
  %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
  %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
  return
}

func.func @cond(%cond: i1, %arg0: i32, %arg1: i32) -> () {
  %0 = emitc.conditional %cond, %arg0, %arg1 : i32
  return
}

func.func @div_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.div" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @div_float(%arg0: f32, %arg1: f32) {
  %1 = "emitc.div" (%arg0, %arg1) : (f32, f32) -> f32
  return
}

func.func @mul_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @mul_float(%arg0: f32, %arg1: f32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (f32, f32) -> f32
  return
}

func.func @rem(%arg0: i32, %arg1: i32) {
  %1 = "emitc.rem" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.sub" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">, %arg3: !emitc.ptr<f32>) {
  %1 = "emitc.sub" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  %2 = "emitc.sub" (%arg0, %arg2) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
  %3 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
  %4 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
  %5 = "emitc.sub" (%arg0, %arg3) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
  return
}

func.func @cmp(%arg0 : i32, %arg1 : f32, %arg2 : i64, %arg3 : f64, %arg4 : !emitc.opaque<"unsigned">, %arg5 : !emitc.opaque<"std::valarray<int>">, %arg6 : !emitc.opaque<"custom">) {
  %1 = "emitc.cmp" (%arg0, %arg0) {predicate = 0} : (i32, i32) -> i1
  %2 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
  %3 = "emitc.cmp" (%arg1, %arg1) {predicate = 1} : (f32, f32) -> i1
  %4 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
  %5 = "emitc.cmp" (%arg2, %arg2) {predicate = 2} : (i64, i64) -> i1
  %6 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
  %7 = "emitc.cmp" (%arg3, %arg3) {predicate = 3} : (f64, f64) -> i1
  %8 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
  %9 = "emitc.cmp" (%arg4, %arg4) {predicate = 4} : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
  %10 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
  %11 = "emitc.cmp" (%arg5, %arg5) {predicate = 5} : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
  %12 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
  %13 = "emitc.cmp" (%arg6, %arg6) {predicate = 6} : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
  %14 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
  return
}

func.func @logical(%arg0: i32, %arg1: i32) {
  %0 = emitc.logical_and %arg0, %arg1 : i32, i32
  %1 = emitc.logical_not %arg0 : i32
  %2 = emitc.logical_or %arg0, %arg1 : i32, i32
  return
}

func.func @unary(%arg0: i32) {
  %0 = emitc.unary_minus %arg0 : (i32) -> i32
  %1 = emitc.unary_plus %arg0 : (i32) -> i32
  return
}

func.func @test_if(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}

func.func @test_if_explicit_yield(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}

func.func @test_if_else(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
    %0 = emitc.call_opaque "func_true"(%arg1) : (f32) -> i32
  } else {
    %0 = emitc.call_opaque "func_false"(%arg1) : (f32) -> i32
  }
  return
}

func.func @test_assign(%arg1: f32) {
  %v = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
  emitc.assign %arg1 : f32 to %v : !emitc.lvalue<f32>
  return
}

func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
  %c7 = "emitc.constant"() {value = 7 : i32} : () -> i32
  %q = emitc.expression %arg1, %c7 : (i32, i32) -> i32 {
    %a = emitc.rem %arg1, %c7 : (i32, i32) -> i32
    emitc.yield %a : i32
  }
  %r = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %q noinline : (i32, i32, i32, f32, f32, i32) -> i32 {
    %a = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    %b = emitc.call_opaque "bar" (%a, %arg2, %q) : (i32, i32, i32) -> (i32)
    %c = emitc.mul %arg3, %arg4 : (f32, f32) -> f32
    %d = emitc.cast %c : f32 to i32
    %e = emitc.sub %b, %d : (i32, i32) -> i32
    emitc.yield %e : i32
  }
  return %r : i32
}

func.func @test_expression_multiple_uses(%arg0: i32, %arg1: i32) -> i32 {
  %r = emitc.expression %arg0, %arg1 : (i32, i32) -> i32 {
    %a = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    %b = emitc.add %a, %arg0 : (i32, i32) -> i32
    %c = emitc.mul %b, %a : (i32, i32) -> i32
    emitc.yield %c : i32
  }
  return %r : i32
}

// CANON-LABEL:   func.func @test_expression_recurring_operands(
// CANON-SAME:      %[[ARG0:.*]]: i32,
// CANON-SAME:      %[[ARG1:.*]]: i32) -> i32 {
// CANON:           %[[EXPRESSION_0:.*]] = emitc.expression %[[ARG0]], %[[ARG1]] : (i32, i32) -> i32 {
// CANON:             %[[VAL_0:.*]] = rem %[[ARG0]], %[[ARG1]] : (i32, i32) -> i32
// CANON:             %[[VAL_1:.*]] = add %[[VAL_0]], %[[ARG0]] : (i32, i32) -> i32
// CANON:             %[[VAL_2:.*]] = mul %[[VAL_1]], %[[VAL_0]] : (i32, i32) -> i32
// CANON:             yield %[[VAL_2]] : i32
// CANON:           }
// CANON:           return %[[EXPRESSION_0]] : i32
// CANON:         }
func.func @test_expression_recurring_operands(%arg0: i32, %arg1: i32) -> i32 {
  %r = emitc.expression %arg0, %arg1, %arg0 : (i32, i32, i32) -> i32 {
  ^bb0(%x: i32, %y: i32, %z: i32):
    %a = emitc.rem %x, %y : (i32, i32) -> i32
    %b = emitc.add %a, %z : (i32, i32) -> i32
    %c = emitc.mul %b, %a : (i32, i32) -> i32
    emitc.yield %c : i32
  }
  return %r : i32
}

func.func @test_for(%arg0 : index, %arg1 : index, %arg2 : index) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 {
    %0 = emitc.call_opaque "func_const"(%i0) : (index) -> i32
  }
  return
}

func.func @test_for_explicit_yield(%arg0 : index, %arg1 : index, %arg2 : index) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 {
    %0 = emitc.call_opaque "func_const"(%i0) : (index) -> i32
    emitc.yield
  }
  return
}

func.func @test_for_not_index_induction(%arg0 : i16, %arg1 : i16, %arg2 : i16) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 : i16 {
    %0 = emitc.call_opaque "func_const"(%i0) : (i16) -> i32
  }
  return
}

func.func @test_subscript(%arg0 : !emitc.array<2x3xf32>, %arg1 : !emitc.ptr<i32>, %arg2 : !emitc.opaque<"std::map<char, int>">, %idx0 : index, %idx1 : i32, %idx2 : !emitc.opaque<"char">) {
  %0 = emitc.subscript %arg0[%idx0, %idx1] : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
  %1 = emitc.subscript %arg1[%idx0] : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
  %2 = emitc.subscript %arg2[%idx2] : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
  return
}

emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "extern \"C\" {"
emitc.verbatim "#endif  // __cplusplus"

emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "}  // extern \"C\""
emitc.verbatim "#endif  // __cplusplus"

emitc.verbatim "typedef int32_t i32;"
emitc.verbatim "typedef float f32;"

// The value is not interpreted as format string if there are no operands.
emitc.verbatim "{} {  }"

func.func @test_verbatim(%arg0 : !emitc.ptr<i32>, %arg1 : i32, %arg2: !emitc.array<3x!emitc.ptr<i32>>) {
  %a = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>

  // Check that the lvalue type can be used by verbatim.
  emitc.verbatim "++{};" args %a : !emitc.lvalue<i32>

  // Check that the array type can be used by verbatim.
  emitc.verbatim "*{}[0] = 1;" args %arg2 : !emitc.array<3x!emitc.ptr<i32>>

  emitc.verbatim "{} + {};" args %arg0, %arg1 : !emitc.ptr<i32>, i32

  // Check there is no ambiguity whether %b is the argument to the emitc.verbatim op.
  emitc.verbatim "b"
  %b = "emitc.constant"(){value = 42 : i32} : () -> i32

  return
}

emitc.global @uninit : i32
emitc.global @myglobal_int : i32 = 4
emitc.global extern @external_linkage : i32
emitc.global static @internal_linkage : i32
emitc.global @myglobal : !emitc.array<2xf32> = dense<4.000000e+00>
emitc.global const @myconstant : !emitc.array<2xi16> = dense<2>

func.func @use_global(%i: index) -> f32 {
  %0 = emitc.get_global @myglobal : !emitc.array<2xf32>
  %1 = emitc.subscript %0[%i] : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
  %2 = emitc.load %1 : <f32>
  return %2 : f32
}

func.func @assign_global(%arg0 : i32) {
  %0 = emitc.get_global @myglobal_int : !emitc.lvalue<i32>
  emitc.assign %arg0 : i32 to %0 : !emitc.lvalue<i32>
  return
}

func.func @member_access(%arg0: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg1: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg2: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) {
  %0 = "emitc.member" (%arg0) {member = "a"} : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
  %1 = "emitc.member" (%arg0) {member = "b"} : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
  %2 = "emitc.member_of_ptr" (%arg1) {member = "a"} : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
  %3 = "emitc.member_of_ptr" (%arg1) {member = "b"} : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
  %4 = "emitc.member_of_ptr" (%arg2) {member = "a"} : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
  %5 = "emitc.member_of_ptr" (%arg2) {member = "b"} : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
  %6 = emitc.load %arg0 : !emitc.lvalue<!emitc.opaque<"mystruct">>
  %7 = "emitc.member" (%6) {member = "a"} : (!emitc.opaque<"mystruct">) -> i32
  return
}

func.func @switch() {
  %0 = "emitc.constant"(){value = 1 : index} : () -> !emitc.ptrdiff_t

  emitc.switch %0 : !emitc.ptrdiff_t
  case 1 {
    %1 = emitc.call_opaque "func_b" () : () -> i32
    emitc.yield
  }
  case 2 {
    %2 = emitc.call_opaque "func_a" () : () -> i32
    emitc.yield
  }
  default {
    %3 = "emitc.constant"(){value = 42.0 : f32} : () -> f32
    emitc.call_opaque "func2" (%3) : (f32) -> ()
  }

  return 
}

emitc.class final @finalClass {
  emitc.field @fieldName0 : !emitc.array<1xf32>
  emitc.field @fieldName1 : !emitc.array<1xf32>
  emitc.func @execute() {
    %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
    %1 = get_field @fieldName0 : !emitc.array<1xf32>
    %2 = get_field @fieldName1 : !emitc.array<1xf32>
    %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
    return
  }
}

func.func @do(%arg0 : !emitc.ptr<i32>) {
  %1 = emitc.literal "1" : i32
  %2 = emitc.literal "2" : i32
  %3 = emitc.literal "3" : i32

  emitc.do {
    emitc.verbatim "printf(\"%d\", *{});" args %arg0 : !emitc.ptr<i32>
  } while {
    %r = emitc.expression %1, %2, %3 : (i32, i32, i32) -> i1 {
      %add = emitc.add %1, %2 : (i32, i32) -> i32
      %cmp = emitc.cmp eq, %add, %3 : (i32, i32) -> i1
      emitc.yield %cmp : i1
    }
    
    emitc.yield %r : i1
  }

  return
}

func.func @address_of(%arg0: !emitc.lvalue<i32>) {
  %1 = emitc.address_of %arg0 : !emitc.lvalue<i32>
  return
}

func.func @dereference(%arg0: !emitc.ptr<i32>) {
  %1 = emitc.dereference %arg0 : !emitc.ptr<i32>
  return
}
"##,
            custom: r##"module {
  emitc.include <"test.h">
  emitc.include "test.h"
  func.func @f(%arg0: i32, %arg1: !emitc.opaque<"int32_t">) {
    %0 = emitc.call_opaque "blah"()  : () -> i64
    emitc.call_opaque "foo"(%0) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index]}> : (i64) -> ()
    return
  }
  emitc.declare_func @func
  emitc.func @func(%arg0: i32) {
    call_opaque "foo"(%arg0)  : (i32) -> ()
    return
  }
  emitc.func @return_i32() -> i32 attributes {specifiers = ["static", "inline"]} {
    %0 = call_opaque "foo"()  : () -> i32
    return %0 : i32
  }
  emitc.func @call() -> i32 {
    %0 = call @return_i32() : () -> i32
    return %0 : i32
  }
  emitc.func private @extern(i32) attributes {specifiers = ["extern"]}
  func.func @cast(%arg0: i32) {
    %0 = emitc.cast %arg0 : i32 to f32
    return
  }
  func.func @cast_array_to_pointer(%arg0: !emitc.array<3xi32>) {
    %0 = emitc.cast %arg0 : !emitc.array<3xi32> to !emitc.ptr<i32>
    return
  }
  func.func @c() {
    %0 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %2 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %3 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    return
  }
  func.func @add_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">) {
    %0 = emitc.add %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %1 = emitc.add %arg0, %arg2 : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    return
  }
  func.func @bitwise(%arg0: i32, %arg1: i32) {
    %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
    %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
    %2 = emitc.bitwise_not %arg0 : (i32) -> i32
    %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
    %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
    %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @cond(%arg0: i1, %arg1: i32, %arg2: i32) {
    %0 = emitc.conditional %arg0, %arg1, %arg2 : i32
    return
  }
  func.func @div_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.div %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @div_float(%arg0: f32, %arg1: f32) {
    %0 = emitc.div %arg0, %arg1 : (f32, f32) -> f32
    return
  }
  func.func @mul_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @mul_float(%arg0: f32, %arg1: f32) {
    %0 = emitc.mul %arg0, %arg1 : (f32, f32) -> f32
    return
  }
  func.func @rem(%arg0: i32, %arg1: i32) {
    %0 = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32, %arg2: !emitc.opaque<"unsigned int">, %arg3: !emitc.ptr<f32>) {
    %0 = emitc.sub %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %1 = emitc.sub %arg0, %arg2 : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %2 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %3 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %4 = emitc.sub %arg0, %arg3 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    return
  }
  func.func @cmp(%arg0: i32, %arg1: f32, %arg2: i64, %arg3: f64, %arg4: !emitc.opaque<"unsigned">, %arg5: !emitc.opaque<"std::valarray<int>">, %arg6: !emitc.opaque<"custom">) {
    %0 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
    %1 = emitc.cmp eq, %arg0, %arg0 : (i32, i32) -> i1
    %2 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
    %3 = emitc.cmp ne, %arg1, %arg1 : (f32, f32) -> i1
    %4 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
    %5 = emitc.cmp lt, %arg2, %arg2 : (i64, i64) -> i1
    %6 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
    %7 = emitc.cmp le, %arg3, %arg3 : (f64, f64) -> i1
    %8 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %9 = emitc.cmp gt, %arg4, %arg4 : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %10 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %11 = emitc.cmp ge, %arg5, %arg5 : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %12 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %13 = emitc.cmp three_way, %arg6, %arg6 : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    return
  }
  func.func @logical(%arg0: i32, %arg1: i32) {
    %0 = emitc.logical_and %arg0, %arg1 : i32, i32
    %1 = emitc.logical_not %arg0 : i32
    %2 = emitc.logical_or %arg0, %arg1 : i32, i32
    return
  }
  func.func @unary(%arg0: i32) {
    %0 = emitc.unary_minus %arg0 : (i32) -> i32
    %1 = emitc.unary_plus %arg0 : (i32) -> i32
    return
  }
  func.func @test_if(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_explicit_yield(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_else(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_true"(%arg1)  : (f32) -> i32
    } else {
      %0 = call_opaque "func_false"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_assign(%arg0: f32) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    emitc.assign %arg0 : f32 to %0 : <f32>
    return
  }
  func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
    %0 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %1 = emitc.expression %arg1, %0 : (i32, i32) -> i32 {
      %3 = rem %arg1, %0 : (i32, i32) -> i32
      yield %3 : i32
    }
    %2 = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %1 : (i32, i32, i32, f32, f32, i32) -> i32 {
      %3 = add %arg0, %arg1 : (i32, i32) -> i32
      %4 = call_opaque "bar"(%3, %arg2, %1)  : (i32, i32, i32) -> i32
      %5 = mul %arg3, %arg4 : (f32, f32) -> f32
      %6 = cast %5 : f32 to i32
      %7 = sub %4, %6 : (i32, i32) -> i32
      yield %7 : i32
    }
    return %2 : i32
  }
  func.func @test_expression_multiple_uses(%arg0: i32, %arg1: i32) -> i32 {
    %0 = emitc.expression %arg0, %arg1 : (i32, i32) -> i32 {
      %1 = rem %arg0, %arg1 : (i32, i32) -> i32
      %2 = add %1, %arg0 : (i32, i32) -> i32
      %3 = mul %2, %1 : (i32, i32) -> i32
      yield %3 : i32
    }
    return %0 : i32
  }
  func.func @test_expression_recurring_operands(%arg0: i32, %arg1: i32) -> i32 {
    %0 = emitc.expression %arg0, %arg1, %arg0 : (i32, i32, i32) -> i32 {
    ^bb0(%arg2: i32, %arg3: i32, %arg4: i32):
      %1 = rem %arg2, %arg3 : (i32, i32) -> i32
      %2 = add %1, %arg4 : (i32, i32) -> i32
      %3 = mul %2, %1 : (i32, i32) -> i32
      yield %3 : i32
    }
    return %0 : i32
  }
  func.func @test_for(%arg0: index, %arg1: index, %arg2: index) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = call_opaque "func_const"(%arg3)  : (index) -> i32
    }
    return
  }
  func.func @test_for_explicit_yield(%arg0: index, %arg1: index, %arg2: index) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = call_opaque "func_const"(%arg3)  : (index) -> i32
    }
    return
  }
  func.func @test_for_not_index_induction(%arg0: i16, %arg1: i16, %arg2: i16) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2  : i16 {
      %0 = call_opaque "func_const"(%arg3)  : (i16) -> i32
    }
    return
  }
  func.func @test_subscript(%arg0: !emitc.array<2x3xf32>, %arg1: !emitc.ptr<i32>, %arg2: !emitc.opaque<"std::map<char, int>">, %arg3: index, %arg4: i32, %arg5: !emitc.opaque<"char">) {
    %0 = emitc.subscript %arg0[%arg3, %arg4] : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %1 = emitc.subscript %arg1[%arg3] : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %2 = emitc.subscript %arg2[%arg5] : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    return
  }
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "extern \22C\22 {"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "}  // extern \22C\22"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "typedef int32_t i32;"
  emitc.verbatim "typedef float f32;"
  emitc.verbatim "{} {  }"
  func.func @test_verbatim(%arg0: !emitc.ptr<i32>, %arg1: i32, %arg2: !emitc.array<3x!emitc.ptr<i32>>) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    emitc.verbatim "++{};" args %0 : !emitc.lvalue<i32>
    emitc.verbatim "*{}[0] = 1;" args %arg2 : !emitc.array<3x!emitc.ptr<i32>>
    emitc.verbatim "{} + {};" args %arg0, %arg1 : !emitc.ptr<i32>, i32
    emitc.verbatim "b"
    %1 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    return
  }
  emitc.global @uninit : i32
  emitc.global @myglobal_int : i32 = 4
  emitc.global extern @external_linkage : i32
  emitc.global static @internal_linkage : i32
  emitc.global @myglobal : !emitc.array<2xf32> = dense<4.000000e+00>
  emitc.global const @myconstant : !emitc.array<2xi16> = dense<2>
  func.func @use_global(%arg0: index) -> f32 {
    %0 = emitc.get_global @myglobal : !emitc.array<2xf32>
    %1 = emitc.subscript %0[%arg0] : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %2 = emitc.load %1 : <f32>
    return %2 : f32
  }
  func.func @assign_global(%arg0: i32) {
    %0 = emitc.get_global @myglobal_int : !emitc.lvalue<i32>
    emitc.assign %arg0 : i32 to %0 : <i32>
    return
  }
  func.func @member_access(%arg0: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg1: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg2: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) {
    %0 = "emitc.member"(%arg0) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %1 = "emitc.member"(%arg0) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %2 = "emitc.member_of_ptr"(%arg1) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %3 = "emitc.member_of_ptr"(%arg1) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %4 = "emitc.member_of_ptr"(%arg2) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %5 = "emitc.member_of_ptr"(%arg2) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %6 = emitc.load %arg0 : <!emitc.opaque<"mystruct">>
    %7 = "emitc.member"(%6) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    return
  }
  func.func @switch() {
    %0 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    emitc.switch %0 : !emitc.ptrdiff_t 
    case 1 {
      %1 = call_opaque "func_b"()  : () -> i32
      yield
    }
    case 2 {
      %1 = call_opaque "func_a"()  : () -> i32
      yield
    }
    default {
      %1 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      call_opaque "func2"(%1)  : (f32) -> ()
    }
    return
  }
  emitc.class final @finalClass {
    emitc.field @fieldName0 : !emitc.array<1xf32>
    emitc.field @fieldName1 : !emitc.array<1xf32>
    emitc.func @execute() {
      %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %1 = get_field @fieldName0 : !emitc.array<1xf32>
      %2 = get_field @fieldName1 : !emitc.array<1xf32>
      %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      return
    }
  }
  func.func @do(%arg0: !emitc.ptr<i32>) {
    %0 = emitc.literal "1" : i32
    %1 = emitc.literal "2" : i32
    %2 = emitc.literal "3" : i32
    emitc.do {
      verbatim "printf(\22%d\22, *{});" args %arg0 : !emitc.ptr<i32>
    } while {
      %3 = expression %0, %1, %2 : (i32, i32, i32) -> i1 {
        %4 = add %0, %1 : (i32, i32) -> i32
        %5 = cmp eq, %4, %2 : (i32, i32) -> i1
        yield %5 : i1
      }
      yield %3 : i1
    }
    return
  }
  func.func @address_of(%arg0: !emitc.lvalue<i32>) {
    %0 = emitc.address_of %arg0 : !emitc.lvalue<i32>
    return
  }
  func.func @dereference(%arg0: !emitc.ptr<i32>) {
    %0 = emitc.dereference %arg0 : !emitc.ptr<i32>
    return
  }
}

"##,
            generic: r##""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
  "emitc.include"() <{include = "test.h"}> : () -> ()
  "func.func"() <{function_type = (i32, !emitc.opaque<"int32_t">) -> (), sym_name = "f"}> ({
  ^bb0(%arg100: i32, %arg101: !emitc.opaque<"int32_t">):
    %106 = "emitc.call_opaque"() <{callee = "blah"}> : () -> i64
    "emitc.call_opaque"(%106) <{args = [0 : index, dense<[0, 1]> : tensor<2xi32>, 0 : index], callee = "foo"}> : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @func}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), sym_name = "func"}> ({
  ^bb0(%arg99: i32):
    "emitc.call_opaque"(%arg99) <{callee = "foo"}> : (i32) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, specifiers = ["static", "inline"], sym_name = "return_i32"}> ({
    %105 = "emitc.call_opaque"() <{callee = "foo"}> : () -> i32
    "emitc.return"(%105) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = () -> i32, sym_name = "call"}> ({
    %104 = "emitc.call"() <{callee = @return_i32}> : () -> i32
    "emitc.return"(%104) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> (), specifiers = ["extern"], sym_name = "extern"}> ({
  }) {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg98: i32):
    %103 = "emitc.cast"(%arg98) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "cast_array_to_pointer"}> ({
  ^bb0(%arg97: !emitc.array<3xi32>):
    %102 = "emitc.cast"(%arg97) : (!emitc.array<3xi32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "c"}> ({
    %98 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    %99 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.size_t
    %100 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ssize_t
    %101 = "emitc.constant"() <{value = 42 : index}> : () -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg95: i32, %arg96: i32):
    %97 = "emitc.add"(%arg95, %arg96) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg92: !emitc.ptr<f32>, %arg93: i32, %arg94: !emitc.opaque<"unsigned int">):
    %95 = "emitc.add"(%arg92, %arg93) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %96 = "emitc.add"(%arg92, %arg94) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg90: i32, %arg91: i32):
    %89 = "emitc.bitwise_and"(%arg90, %arg91) : (i32, i32) -> i32
    %90 = "emitc.bitwise_left_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %91 = "emitc.bitwise_not"(%arg90) : (i32) -> i32
    %92 = "emitc.bitwise_or"(%arg90, %arg91) : (i32, i32) -> i32
    %93 = "emitc.bitwise_right_shift"(%arg90, %arg91) : (i32, i32) -> i32
    %94 = "emitc.bitwise_xor"(%arg90, %arg91) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32, i32) -> (), sym_name = "cond"}> ({
  ^bb0(%arg87: i1, %arg88: i32, %arg89: i32):
    %88 = "emitc.conditional"(%arg87, %arg88, %arg89) : (i1, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg85: i32, %arg86: i32):
    %87 = "emitc.div"(%arg85, %arg86) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "div_float"}> ({
  ^bb0(%arg83: f32, %arg84: f32):
    %86 = "emitc.div"(%arg83, %arg84) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg81: i32, %arg82: i32):
    %85 = "emitc.mul"(%arg81, %arg82) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "mul_float"}> ({
  ^bb0(%arg79: f32, %arg80: f32):
    %84 = "emitc.mul"(%arg79, %arg80) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg77: i32, %arg78: i32):
    %83 = "emitc.rem"(%arg77, %arg78) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg75: i32, %arg76: i32):
    %82 = "emitc.sub"(%arg75, %arg76) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32, !emitc.opaque<"unsigned int">, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg71: !emitc.ptr<f32>, %arg72: i32, %arg73: !emitc.opaque<"unsigned int">, %arg74: !emitc.ptr<f32>):
    %77 = "emitc.sub"(%arg71, %arg72) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    %78 = "emitc.sub"(%arg71, %arg73) : (!emitc.ptr<f32>, !emitc.opaque<"unsigned int">) -> !emitc.ptr<f32>
    %79 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    %80 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> i32
    %81 = "emitc.sub"(%arg71, %arg74) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.ptrdiff_t
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, i64, f64, !emitc.opaque<"unsigned">, !emitc.opaque<"std::valarray<int>">, !emitc.opaque<"custom">) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg64: i32, %arg65: f32, %arg66: i64, %arg67: f64, %arg68: !emitc.opaque<"unsigned">, %arg69: !emitc.opaque<"std::valarray<int>">, %arg70: !emitc.opaque<"custom">):
    %63 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %64 = "emitc.cmp"(%arg64, %arg64) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %65 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %66 = "emitc.cmp"(%arg65, %arg65) <{predicate = 1 : i64}> : (f32, f32) -> i1
    %67 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %68 = "emitc.cmp"(%arg66, %arg66) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %69 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %70 = "emitc.cmp"(%arg67, %arg67) <{predicate = 3 : i64}> : (f64, f64) -> i1
    %71 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %72 = "emitc.cmp"(%arg68, %arg68) <{predicate = 4 : i64}> : (!emitc.opaque<"unsigned">, !emitc.opaque<"unsigned">) -> i1
    %73 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %74 = "emitc.cmp"(%arg69, %arg69) <{predicate = 5 : i64}> : (!emitc.opaque<"std::valarray<int>">, !emitc.opaque<"std::valarray<int>">) -> !emitc.opaque<"std::valarray<bool>">
    %75 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    %76 = "emitc.cmp"(%arg70, %arg70) <{predicate = 6 : i64}> : (!emitc.opaque<"custom">, !emitc.opaque<"custom">) -> !emitc.opaque<"custom">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "logical"}> ({
  ^bb0(%arg62: i32, %arg63: i32):
    %60 = "emitc.logical_and"(%arg62, %arg63) : (i32, i32) -> i1
    %61 = "emitc.logical_not"(%arg62) : (i32) -> i1
    %62 = "emitc.logical_or"(%arg62, %arg63) : (i32, i32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg61: i32):
    %58 = "emitc.unary_minus"(%arg61) : (i32) -> i32
    %59 = "emitc.unary_plus"(%arg61) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg59: i1, %arg60: f32):
    "emitc.if"(%arg59) ({
      %57 = "emitc.call_opaque"(%arg60) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_explicit_yield"}> ({
  ^bb0(%arg57: i1, %arg58: f32):
    "emitc.if"(%arg57) ({
      %56 = "emitc.call_opaque"(%arg58) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg55: i1, %arg56: f32):
    "emitc.if"(%arg55) ({
      %55 = "emitc.call_opaque"(%arg56) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %54 = "emitc.call_opaque"(%arg56) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_assign"}> ({
  ^bb0(%arg54: f32):
    %53 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f32>
    "emitc.assign"(%53, %arg54) : (!emitc.lvalue<f32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg41: i32, %arg42: i32, %arg43: i32, %arg44: f32, %arg45: f32):
    %44 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %45 = "emitc.expression"(%arg42, %44) ({
    ^bb0(%arg52: i32, %arg53: i32):
      %52 = "emitc.rem"(%arg52, %arg53) : (i32, i32) -> i32
      "emitc.yield"(%52) : (i32) -> ()
    }) : (i32, i32) -> i32
    %46 = "emitc.expression"(%arg41, %arg42, %arg43, %arg44, %arg45, %45) <{do_not_inline}> ({
    ^bb0(%arg46: i32, %arg47: i32, %arg48: i32, %arg49: f32, %arg50: f32, %arg51: i32):
      %47 = "emitc.add"(%arg46, %arg47) : (i32, i32) -> i32
      %48 = "emitc.call_opaque"(%47, %arg48, %arg51) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %49 = "emitc.mul"(%arg49, %arg50) : (f32, f32) -> f32
      %50 = "emitc.cast"(%49) : (f32) -> i32
      %51 = "emitc.sub"(%48, %50) : (i32, i32) -> i32
      "emitc.yield"(%51) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%46) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_multiple_uses"}> ({
  ^bb0(%arg37: i32, %arg38: i32):
    %40 = "emitc.expression"(%arg37, %arg38) ({
    ^bb0(%arg39: i32, %arg40: i32):
      %41 = "emitc.rem"(%arg39, %arg40) : (i32, i32) -> i32
      %42 = "emitc.add"(%41, %arg39) : (i32, i32) -> i32
      %43 = "emitc.mul"(%42, %41) : (i32, i32) -> i32
      "emitc.yield"(%43) : (i32) -> ()
    }) : (i32, i32) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_expression_recurring_operands"}> ({
  ^bb0(%arg32: i32, %arg33: i32):
    %36 = "emitc.expression"(%arg32, %arg33, %arg32) ({
    ^bb0(%arg34: i32, %arg35: i32, %arg36: i32):
      %37 = "emitc.rem"(%arg34, %arg35) : (i32, i32) -> i32
      %38 = "emitc.add"(%37, %arg36) : (i32, i32) -> i32
      %39 = "emitc.mul"(%38, %37) : (i32, i32) -> i32
      "emitc.yield"(%39) : (i32) -> ()
    }) : (i32, i32, i32) -> i32
    "func.return"(%36) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg28: index, %arg29: index, %arg30: index):
    "emitc.for"(%arg28, %arg29, %arg30) ({
    ^bb0(%arg31: index):
      %35 = "emitc.call_opaque"(%arg31) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for_explicit_yield"}> ({
  ^bb0(%arg24: index, %arg25: index, %arg26: index):
    "emitc.for"(%arg24, %arg25, %arg26) ({
    ^bb0(%arg27: index):
      %34 = "emitc.call_opaque"(%arg27) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16, i16) -> (), sym_name = "test_for_not_index_induction"}> ({
  ^bb0(%arg20: i16, %arg21: i16, %arg22: i16):
    "emitc.for"(%arg20, %arg21, %arg22) ({
    ^bb0(%arg23: i16):
      %33 = "emitc.call_opaque"(%arg23) <{callee = "func_const"}> : (i16) -> i32
      "emitc.yield"() : () -> ()
    }) : (i16, i16, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.array<2x3xf32>, !emitc.ptr<i32>, !emitc.opaque<"std::map<char, int>">, index, i32, !emitc.opaque<"char">) -> (), sym_name = "test_subscript"}> ({
  ^bb0(%arg14: !emitc.array<2x3xf32>, %arg15: !emitc.ptr<i32>, %arg16: !emitc.opaque<"std::map<char, int>">, %arg17: index, %arg18: i32, %arg19: !emitc.opaque<"char">):
    %30 = "emitc.subscript"(%arg14, %arg17, %arg18) : (!emitc.array<2x3xf32>, index, i32) -> !emitc.lvalue<f32>
    %31 = "emitc.subscript"(%arg15, %arg17) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    %32 = "emitc.subscript"(%arg16, %arg19) : (!emitc.opaque<"std::map<char, int>">, !emitc.opaque<"char">) -> !emitc.lvalue<!emitc.opaque<"int">>
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.verbatim"() <{value = "{} {  }"}> : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>, i32, !emitc.array<3x!emitc.ptr<i32>>) -> (), sym_name = "test_verbatim"}> ({
  ^bb0(%arg11: !emitc.ptr<i32>, %arg12: i32, %arg13: !emitc.array<3x!emitc.ptr<i32>>):
    %28 = "emitc.variable"() <{value = #emitc.opaque<"1">}> : () -> !emitc.lvalue<i32>
    "emitc.verbatim"(%28) <{value = "++{};"}> : (!emitc.lvalue<i32>) -> ()
    "emitc.verbatim"(%arg13) <{value = "*{}[0] = 1;"}> : (!emitc.array<3x!emitc.ptr<i32>>) -> ()
    "emitc.verbatim"(%arg11, %arg12) <{value = "{} + {};"}> : (!emitc.ptr<i32>, i32) -> ()
    "emitc.verbatim"() <{value = "b"}> : () -> ()
    %29 = "emitc.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = 4 : i32, sym_name = "myglobal_int", type = i32}> : () -> ()
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
  "emitc.global"() <{static_specifier, sym_name = "internal_linkage", type = i32}> : () -> ()
  "emitc.global"() <{initial_value = dense<4.000000e+00> : tensor<2xf32>, sym_name = "myglobal", type = !emitc.array<2xf32>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<2> : tensor<2xi16>, sym_name = "myconstant", type = !emitc.array<2xi16>}> : () -> ()
  "func.func"() <{function_type = (index) -> f32, sym_name = "use_global"}> ({
  ^bb0(%arg10: index):
    %25 = "emitc.get_global"() <{name = @myglobal}> : () -> !emitc.array<2xf32>
    %26 = "emitc.subscript"(%25, %arg10) : (!emitc.array<2xf32>, index) -> !emitc.lvalue<f32>
    %27 = "emitc.load"(%26) : (!emitc.lvalue<f32>) -> f32
    "func.return"(%27) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "assign_global"}> ({
  ^bb0(%arg9: i32):
    %24 = "emitc.get_global"() <{name = @myglobal_int}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%24, %arg9) : (!emitc.lvalue<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<!emitc.opaque<"mystruct">>, !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> (), sym_name = "member_access"}> ({
  ^bb0(%arg6: !emitc.lvalue<!emitc.opaque<"mystruct">>, %arg7: !emitc.lvalue<!emitc.opaque<"mystruct_ptr">>, %arg8: !emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>):
    %16 = "emitc.member"(%arg6) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.lvalue<i32>
    %17 = "emitc.member"(%arg6) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.array<2xi32>
    %18 = "emitc.member_of_ptr"(%arg7) <{member = "a"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.lvalue<i32>
    %19 = "emitc.member_of_ptr"(%arg7) <{member = "b"}> : (!emitc.lvalue<!emitc.opaque<"mystruct_ptr">>) -> !emitc.array<2xi32>
    %20 = "emitc.member_of_ptr"(%arg8) <{member = "a"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.lvalue<i32>
    %21 = "emitc.member_of_ptr"(%arg8) <{member = "b"}> : (!emitc.lvalue<!emitc.ptr<!emitc.opaque<"mystruct">>>) -> !emitc.array<2xi32>
    %22 = "emitc.load"(%arg6) : (!emitc.lvalue<!emitc.opaque<"mystruct">>) -> !emitc.opaque<"mystruct">
    %23 = "emitc.member"(%22) <{member = "a"}> : (!emitc.opaque<"mystruct">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "switch"}> ({
    %12 = "emitc.constant"() <{value = 1 : index}> : () -> !emitc.ptrdiff_t
    "emitc.switch"(%12) <{cases = array<i64: 1, 2>}> ({
      %15 = "emitc.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "emitc.call_opaque"(%15) <{callee = "func2"}> : (f32) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %14 = "emitc.call_opaque"() <{callee = "func_b"}> : () -> i32
      "emitc.yield"() : () -> ()
    }, {
      %13 = "emitc.call_opaque"() <{callee = "func_a"}> : () -> i32
      "emitc.yield"() : () -> ()
    }) : (!emitc.ptrdiff_t) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %8 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %9 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %10 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %11 = "emitc.subscript"(%9, %8) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "do"}> ({
  ^bb0(%arg2: !emitc.ptr<i32>):
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    %3 = "emitc.literal"() <{value = "2"}> : () -> i32
    %4 = "emitc.literal"() <{value = "3"}> : () -> i32
    "emitc.do"() ({
      "emitc.verbatim"(%arg2) <{value = "printf(\22%d\22, *{});"}> : (!emitc.ptr<i32>) -> ()
    }, {
      %5 = "emitc.expression"(%2, %3, %4) ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        %6 = "emitc.add"(%arg3, %arg4) : (i32, i32) -> i32
        %7 = "emitc.cmp"(%6, %arg5) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%7) : (i1) -> ()
      }) : (i32, i32, i32) -> i1
      "emitc.yield"(%5) : (i1) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.lvalue<i32>) -> (), sym_name = "address_of"}> ({
  ^bb0(%arg1: !emitc.lvalue<i32>):
    %1 = "emitc.address_of"(%arg1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
        }
    }
}

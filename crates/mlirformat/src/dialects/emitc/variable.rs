#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.variable`: Variable operation
///
/// The `emitc.variable` operation produces an SSA value equal to some value
/// specified by an attribute. This can be used to form simple integer and
/// floating point variables, as well as more exotic things like tensor
/// variables. The `emitc.variable` operation also supports the EmitC opaque
/// attribute and the EmitC opaque type. If further supports the EmitC
/// pointer type, whereas folding is not supported.
/// The `emitc.variable` is emitted as a C/C++ local variable.
///
/// Example:
///
/// ```mlir
/// // Integer variable
/// %0 = "emitc.variable"(){value = 42 : i32} : () -> !emitc.lvalue<i32>
///
/// // Variable emitted as `int32_t* = NULL;`
/// %1 = "emitc.variable"() {value = #emitc.opaque<"NULL">}
///   : () -> !emitc.lvalue<!emitc.ptr<!emitc.opaque<"int32_t">>>
/// ```
///
/// Since folding is not supported, it can be used with pointers.
/// As an example, it is valid to create pointers to `variable` operations
/// by using `address_of` operations and pass these to a `call` operation.
/// ```mlir
/// %0 = "emitc.variable"() {value = 0 : i32} : () -> !emitc.lvalue<i32>
/// %1 = "emitc.variable"() {value = 0 : i32} : () -> !emitc.lvalue<i32>
/// %2 = emitc.address_of %0 : !emitc.lvalue<i32>
/// %3 = emitc.address_of %1 : !emitc.lvalue<i32>
/// emitc.call_opaque "write"(%2, %3)
///   : (!emitc.ptr<i32>, !emitc.ptr<i32>) -> ()
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op(
    "emitc.variable",
    results(result),
    effects(alloc(result = 0))
)]
pub struct VariableOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept variable_accept_0 {
            input: r##"emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "extern \"C\" {"
emitc.verbatim "#endif  // __cplusplus"
emitc.verbatim "#ifdef __cplusplus"
emitc.verbatim "}  // extern \"C\""
emitc.verbatim "#endif  // __cplusplus"

emitc.verbatim "typedef int32_t i32;"
emitc.verbatim "typedef float f32;"

emitc.func @func(%arg: f32) {
  %a = "emitc.variable"(){value = #emitc.opaque<"">} : () -> !emitc.array<3x7xi32>

  emitc.verbatim "{}" args %arg : f32

  emitc.verbatim "{} {{a" args %arg : f32

  emitc.verbatim "#pragma my var={} property" args %arg : f32

  emitc.verbatim "#pragma my2 var={} property" args %a : !emitc.array<3x7xi32>

  emitc.return
}
"##,
            custom: r##"module {
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "extern \22C\22 {"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "#ifdef __cplusplus"
  emitc.verbatim "}  // extern \22C\22"
  emitc.verbatim "#endif  // __cplusplus"
  emitc.verbatim "typedef int32_t i32;"
  emitc.verbatim "typedef float f32;"
  emitc.func @func(%arg0: f32) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<3x7xi32>
    verbatim "{}" args %arg0 : f32
    verbatim "{} {{a" args %arg0 : f32
    verbatim "#pragma my var={} property" args %arg0 : f32
    verbatim "#pragma my2 var={} property" args %0 : !emitc.array<3x7xi32>
    return
  }
}

"##,
            generic: r##""builtin.module"() ({
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "extern \22C\22 {"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "#ifdef __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "}  // extern \22C\22"}> : () -> ()
  "emitc.verbatim"() <{value = "#endif  // __cplusplus"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef int32_t i32;"}> : () -> ()
  "emitc.verbatim"() <{value = "typedef float f32;"}> : () -> ()
  "emitc.func"() <{function_type = (f32) -> (), sym_name = "func"}> ({
  ^bb0(%arg0: f32):
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<3x7xi32>
    "emitc.verbatim"(%arg0) <{value = "{}"}> : (f32) -> ()
    "emitc.verbatim"(%arg0) <{value = "{} {{a"}> : (f32) -> ()
    "emitc.verbatim"(%arg0) <{value = "#pragma my var={} property"}> : (f32) -> ()
    "emitc.verbatim"(%0) <{value = "#pragma my2 var={} property"}> : (!emitc.array<3x7xi32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
        }
        accept variable_accept_1 {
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
        accept variable_accept_2 {
            input: r#"func.func @emitc_variable() {
  %c0 = "emitc.variable"(){value = #emitc.opaque<"">} : () -> !emitc.lvalue<i32>
  %c1 = "emitc.variable"(){value = 42 : i32} : () -> !emitc.lvalue<i32>
  %c2 = "emitc.variable"(){value = -1 : i32} : () -> !emitc.lvalue<i32>
  %c3 = "emitc.variable"(){value = -1 : si8} : () -> !emitc.lvalue<si8>
  %c4 = "emitc.variable"(){value = 255 : ui8} : () -> !emitc.lvalue<ui8>
  %c5 = "emitc.variable"(){value = #emitc.opaque<"">} : () -> !emitc.lvalue<!emitc.ptr<i32>>
  %c6 = "emitc.variable"(){value = #emitc.opaque<"NULL">} : () -> !emitc.lvalue<!emitc.ptr<i32>>
  %c7 = "emitc.variable"(){value = #emitc.opaque<"">} : () -> !emitc.array<3x7xi32>
  %c8 = "emitc.variable"(){value = #emitc.opaque<"">} : () -> !emitc.array<5x!emitc.ptr<i8>>
  return
}
"#,
            custom: r#"module {
  func.func @emitc_variable() {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %1 = "emitc.variable"() <{value = 42 : i32}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = -1 : i32}> : () -> !emitc.lvalue<i32>
    %3 = "emitc.variable"() <{value = -1 : si8}> : () -> !emitc.lvalue<si8>
    %4 = "emitc.variable"() <{value = 255 : ui8}> : () -> !emitc.lvalue<ui8>
    %5 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<!emitc.ptr<i32>>
    %6 = "emitc.variable"() <{value = #emitc.opaque<"NULL">}> : () -> !emitc.lvalue<!emitc.ptr<i32>>
    %7 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<3x7xi32>
    %8 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<5x!emitc.ptr<i8>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "emitc_variable"}> ({
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %1 = "emitc.variable"() <{value = 42 : i32}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = -1 : i32}> : () -> !emitc.lvalue<i32>
    %3 = "emitc.variable"() <{value = -1 : si8}> : () -> !emitc.lvalue<si8>
    %4 = "emitc.variable"() <{value = 255 : ui8}> : () -> !emitc.lvalue<ui8>
    %5 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<!emitc.ptr<i32>>
    %6 = "emitc.variable"() <{value = #emitc.opaque<"NULL">}> : () -> !emitc.lvalue<!emitc.ptr<i32>>
    %7 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<3x7xi32>
    %8 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.array<5x!emitc.ptr<i8>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

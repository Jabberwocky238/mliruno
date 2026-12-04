#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.verbatim`: Verbatim operation
///
/// The `emitc.verbatim` operation produces no results and the value is emitted as is
/// followed by a line break  ('\n' character) during translation.
///
/// Note: Use with caution. This operation can have arbitrary effects on the
/// semantics of the emitted code. Use semantically more meaningful operations
/// whenever possible. Additionally this op is *NOT* intended to be used to
/// inject large snippets of code.
///
/// This operation can be used in situations where a more suitable operation is
/// not yet implemented in the dialect or where preprocessor directives
/// interfere with the structure of the code. One example of this is to declare
/// the linkage of external symbols to make the generated code usable in both C
/// and C++ contexts:
///
/// ```c++
/// #ifdef __cplusplus
/// extern "C" {
/// #endif
///
/// ...
///
/// #ifdef __cplusplus
/// }
/// #endif
/// ```
///
/// If the `emitc.verbatim` op has operands, then the `value` is interpreted as
/// format string, where `{}` is a placeholder for an operand in their order.
/// For example, `emitc.verbatim "#pragma my src={} dst={}" %src, %dest : i32, i32`
/// would be emitted as `#pragma my src=a dst=b` if `%src` became `a` and
/// `%dest` became `b` in the C code.
/// `{{` in the format string is interpreted as a single `{` and doesn't introduce
/// a placeholder.
///
/// Example:
///
/// ```mlir
/// emitc.verbatim "typedef float f32;"
/// emitc.verbatim "#pragma my var={} property" args %arg : f32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// typedef float f32;
/// #pragma my var=v1 property
/// ```
#[mlir::op(
    "emitc.verbatim",
    format = "$value (`args` $fmtArgs^ `:` type($fmtArgs))? attr-dict",
    ods("value" = C::Str)
)]
pub struct VerbatimOp<'a> {
    #[slot(fmt_args_ty, name = "fmtArgs")]
    pub fmt_args: Vec<ValueId>,
    pub value: Attribute<'a>,
    pub fmt_args_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept verbatim_accept_0 {
            input: r#"func.func @no_extra_semicolon(%arg0: i1) {
  emitc.if %arg0 {
    emitc.include "myheader.h"
    emitc.if %arg0 {
    }
    emitc.verbatim "return;"
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_extra_semicolon(%arg0: i1) {
    emitc.if %arg0 {
      include "myheader.h"
      if %arg0 {
      }
      verbatim "return;"
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "no_extra_semicolon"}> ({
  ^bb0(%arg0: i1):
    "emitc.if"(%arg0) ({
      "emitc.include"() <{include = "myheader.h"}> : () -> ()
      "emitc.if"(%arg0) ({
        "emitc.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "emitc.verbatim"() <{value = "return;"}> : () -> ()
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept verbatim_accept_1 {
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
    }
}

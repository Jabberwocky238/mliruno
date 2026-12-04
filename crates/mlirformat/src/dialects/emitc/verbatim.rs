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
#[mlir::op("emitc.verbatim", format = "$value (`args` $fmtArgs^ `:` type($fmtArgs))? attr-dict", ods("value" = C::Str))]
pub struct VerbatimOp<'a> {
    #[slot(fmt_args_ty, name = "fmtArgs")]
    pub fmt_args: Vec<ValueId>,
    pub value: Attribute<'a>,
    pub fmt_args_ty: Vec<Type<'a>>,
}

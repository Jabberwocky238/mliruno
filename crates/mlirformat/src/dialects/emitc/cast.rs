#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.cast`: Cast operation
///
/// The `emitc.cast` operation performs an explicit type conversion and is emitted
/// as a C-style cast expression. It can be applied to integer, float, index
/// and EmitC types.
///
/// Example:
///
/// ```mlir
/// // Cast from `int32_t` to `float`
/// %0 = emitc.cast %arg0: i32 to f32
///
/// // Cast from `void` to `int32_t` pointer
/// %1 = emitc.cast %arg1 :
///     !emitc.ptr<!emitc.opaque<"void">> to !emitc.ptr<i32>
/// ```
///
/// In general, C++ cast expressions cannot always be assumed to be pure:
/// they may invoke user-defined conversions or be affected by floating-point
/// environment settings. However, in many practical cases, such as integer
/// casts without operator overloading, the cast is pure and can be treated as
/// speculatable and side-effect-free. For such cases, the `pure` attribute
/// may be used.
///
/// When `pure` attribute is set, `getSpeculatability()` returns `Speculatable`
/// and `getEffects()` reports no effects. It is UB if the `pure` attribute is
/// set and the actual conversion is not pure, e.g. when the user-defined
/// conversion has memory effects.
#[mlir::op("emitc.cast", format = "$source attr-dict `:` type($source) `to` type($dest)", results(dest), traits(ConditionallySpeculatable), effects(custom), ods("pure" = C::Unit))]
pub struct CastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub pure: bool,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

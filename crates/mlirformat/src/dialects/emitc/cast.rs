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
#[mlir::op(
    "emitc.cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(ConditionallySpeculatable),
    effects(custom),
    ods("pure" = C::Unit)
)]
pub struct CastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub pure: bool,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for CastOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_one_to_one(inputs, outputs).is_some()
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for CastOp<'a> {
    /// `CastOp::getSpeculatability` (EmitC.cpp): a pure cast
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if self.pure { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for CastOp<'a> {
    /// `emitc::CastOp::getEffects` (EmitC.cpp): none where pure, else a read and a write
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = (ssa, op);
        if self.pure {
            return alloc::vec::Vec::new();
        }
        alloc::vec![E::on(EffectKind::Read, None), E::on(EffectKind::Write, None)]
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cast_accept_0 {
            input: r#"func.func @no_fold_cast_to_f32(%arg0: i32) {
  %1 = emitc.cast %arg0: i32 to f32
  return
}

func.func @fold_cast_to_i64(%arg0: i32) {
  %1 = emitc.cast %arg0 {pure} : i32 to i64
  return
}
"#,
            custom: r#"module {
  func.func @no_fold_cast_to_f32(%arg0: i32) {
    %0 = emitc.cast %arg0 : i32 to f32
    return
  }
  func.func @fold_cast_to_i64(%arg0: i32) {
    %0 = emitc.cast %arg0 {pure} : i32 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "no_fold_cast_to_f32"}> ({
  ^bb0(%arg1: i32):
    %1 = "emitc.cast"(%arg1) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "fold_cast_to_i64"}> ({
  ^bb0(%arg0: i32):
    %0 = "emitc.cast"(%arg0) <{pure}> : (i32) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_1 {
            input: r#"func.func @cast(%arg0 : i32) {
  %1 = emitc.cast %arg0: i32 to ui32

  %2 = emitc.cast %arg0: i32 to i64
  %3 = emitc.cast %arg0: i32 to ui64

  %4 = emitc.cast %arg0: i32 to f32
  %5 = emitc.cast %arg0: i32 to f64

  %6 = emitc.cast %arg0: i32 to i1

  %7 = emitc.cast %arg0: i32 to !emitc.opaque<"mytype">
  return
}

func.func @cast_ptr(%arg0 : !emitc.ptr<!emitc.opaque<"void">>) {
  %1 = emitc.cast %arg0 : !emitc.ptr<!emitc.opaque<"void">> to !emitc.ptr<i32>
  return
}
"#,
            custom: r#"module {
  func.func @cast(%arg0: i32) {
    %0 = emitc.cast %arg0 : i32 to ui32
    %1 = emitc.cast %arg0 : i32 to i64
    %2 = emitc.cast %arg0 : i32 to ui64
    %3 = emitc.cast %arg0 : i32 to f32
    %4 = emitc.cast %arg0 : i32 to f64
    %5 = emitc.cast %arg0 : i32 to i1
    %6 = emitc.cast %arg0 : i32 to !emitc.opaque<"mytype">
    return
  }
  func.func @cast_ptr(%arg0: !emitc.ptr<!emitc.opaque<"void">>) {
    %0 = emitc.cast %arg0 : !emitc.ptr<!emitc.opaque<"void">> to !emitc.ptr<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "cast"}> ({
  ^bb0(%arg1: i32):
    %1 = "emitc.cast"(%arg1) : (i32) -> ui32
    %2 = "emitc.cast"(%arg1) : (i32) -> i64
    %3 = "emitc.cast"(%arg1) : (i32) -> ui64
    %4 = "emitc.cast"(%arg1) : (i32) -> f32
    %5 = "emitc.cast"(%arg1) : (i32) -> f64
    %6 = "emitc.cast"(%arg1) : (i32) -> i1
    %7 = "emitc.cast"(%arg1) : (i32) -> !emitc.opaque<"mytype">
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<!emitc.opaque<"void">>) -> (), sym_name = "cast_ptr"}> ({
  ^bb0(%arg0: !emitc.ptr<!emitc.opaque<"void">>):
    %0 = "emitc.cast"(%arg0) : (!emitc.ptr<!emitc.opaque<"void">>) -> !emitc.ptr<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

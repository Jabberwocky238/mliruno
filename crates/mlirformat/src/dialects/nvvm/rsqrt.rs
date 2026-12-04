#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.rsqrt`: Reciprocal square root (fast approximation)
///
/// Computes an approximation of the reciprocal of the square root of the
/// input value: `d = 1 / sqrt(a)`. Supports both f32 and f64. The maximum
/// relative error for the f32 form over the entire positive finite range
/// is 2^-22.9.
///
/// The `ftz` attribute, when set, flushes subnormal inputs and results to
/// sign-preserving zero. For f64 inputs, `ftz=true` selects a coarser
/// approximation that uses only the upper 32 bits of the input (the lower
/// 32 bits of the result are zeroed).
///
/// For more information, see PTX ISA:
/// [rsqrt](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-rsqrt)
#[mlir::op(
    "nvvm.rsqrt",
    format = "$src attr-dict `:` type($src)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("ftz" = C::Bool),
    types(
        "src" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    )
)]
pub struct RsqrtOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rsqrt_accept_0 {
            input: r#"llvm.func @rsqrt_f32(%a : f32) -> f32 {
  %r1 = nvvm.rsqrt %a : f32
  %r2 = nvvm.rsqrt %r1 {ftz = true} : f32
  llvm.return %r2 : f32
}

llvm.func @rsqrt_f64(%a : f64) -> f64 {
  %r1 = nvvm.rsqrt %a : f64
  %r2 = nvvm.rsqrt %r1 {ftz = true} : f64
  llvm.return %r2 : f64
}
"#,
            custom: r#"module {
  llvm.func @rsqrt_f32(%arg0: f32) -> f32 {
    %0 = nvvm.rsqrt %arg0 : f32
    %1 = nvvm.rsqrt %0 {ftz = true} : f32
    llvm.return %1 : f32
  }
  llvm.func @rsqrt_f64(%arg0: f64) -> f64 {
    %0 = nvvm.rsqrt %arg0 : f64
    %1 = nvvm.rsqrt %0 {ftz = true} : f64
    llvm.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rsqrt_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %2 = "nvvm.rsqrt"(%arg1) <{ftz = false}> : (f32) -> f32
    %3 = "nvvm.rsqrt"(%2) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64)>, linkage = #llvm.linkage<external>, sym_name = "rsqrt_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64):
    %0 = "nvvm.rsqrt"(%arg0) <{ftz = false}> : (f64) -> f64
    %1 = "nvvm.rsqrt"(%0) <{ftz = true}> : (f64) -> f64
    "llvm.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

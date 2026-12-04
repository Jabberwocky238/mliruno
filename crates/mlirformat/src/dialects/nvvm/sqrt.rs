#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;

/// `nvvm.sqrt`: Take the square root of a value
///
/// Compute sqrt(src) and store the result in res.
///
/// For more information, see PTX ISA:
/// [sqrt](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sqrt)
#[mlir::op(
    "nvvm.sqrt",
    format = "$src attr-dict `:` type($src)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods(
        "rnd" = C::DialectCases(
            "nvvm.fp_rnd_mode",
            Pick::OneOf(&[
                "none",
                "rm",
                "rn",
                "rp",
                "rz"
            ])
        ),
        "ftz" = C::Bool
    ),
    types(
        "src" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    ),
    verifier
)]
pub struct SqrtOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'a>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for SqrtOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            if Rules::case(op, "rnd", "none") == "none" {
                return Err("rounding mode cannot be None".into());
            }
            if is(FloatKind::F64) && Rules::flag(op, "ftz") {
                return Err("FTZ is not supported for f64".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sqrt_accept_0 {
            input: r#"llvm.func @sqrt_f32(%a : f32) -> f32 {
  %r1 = nvvm.sqrt %a  {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %r2 = nvvm.sqrt %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %r3 = nvvm.sqrt %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %r4 = nvvm.sqrt %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %r5 = nvvm.sqrt %r4 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f32
  %r6 = nvvm.sqrt %r5 {rnd = #nvvm.fp_rnd_mode<rz>, ftz = true} : f32
  %r7 = nvvm.sqrt %r6 {rnd = #nvvm.fp_rnd_mode<rm>, ftz = true} : f32
  %r8 = nvvm.sqrt %r7 {rnd = #nvvm.fp_rnd_mode<rp>, ftz = true} : f32
  llvm.return %r8 : f32
}

llvm.func @sqrt_f64(%a : f64) -> f64 {
  %r1 = nvvm.sqrt %a  {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %r2 = nvvm.sqrt %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  %r3 = nvvm.sqrt %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %r4 = nvvm.sqrt %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  llvm.return %r4 : f64
}

llvm.func @sqrt_approx(%a : f32) -> f32 {
  %r1 = nvvm.sqrt.approx %a  : f32
  %r2 = nvvm.sqrt.approx %r1 {ftz = true} : f32
  llvm.return %r2 : f32
}
"#,
            custom: r#"module {
  llvm.func @sqrt_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sqrt %arg0 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %1 = nvvm.sqrt %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %2 = nvvm.sqrt %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %3 = nvvm.sqrt %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %4 = nvvm.sqrt %3 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %5 = nvvm.sqrt %4 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %6 = nvvm.sqrt %5 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %7 = nvvm.sqrt %6 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    llvm.return %7 : f32
  }
  llvm.func @sqrt_f64(%arg0: f64) -> f64 {
    %0 = nvvm.sqrt %arg0 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %1 = nvvm.sqrt %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    %2 = nvvm.sqrt %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %3 = nvvm.sqrt %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    llvm.return %3 : f64
  }
  llvm.func @sqrt_approx(%arg0: f32) -> f32 {
    %0 = nvvm.sqrt.approx %arg0 : f32
    %1 = nvvm.sqrt.approx %0 {ftz = true} : f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32):
    %6 = "nvvm.sqrt"(%arg2) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32) -> f32
    %7 = "nvvm.sqrt"(%6) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32) -> f32
    %8 = "nvvm.sqrt"(%7) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32) -> f32
    %9 = "nvvm.sqrt"(%8) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32) -> f32
    %10 = "nvvm.sqrt"(%9) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32) -> f32
    %11 = "nvvm.sqrt"(%10) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32) -> f32
    %12 = "nvvm.sqrt"(%11) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32) -> f32
    %13 = "nvvm.sqrt"(%12) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32) -> f32
    "llvm.return"(%13) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f64):
    %2 = "nvvm.sqrt"(%arg1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f64) -> f64
    %3 = "nvvm.sqrt"(%2) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f64) -> f64
    %4 = "nvvm.sqrt"(%3) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f64) -> f64
    %5 = "nvvm.sqrt"(%4) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f64) -> f64
    "llvm.return"(%5) : (f64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_approx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.sqrt.approx"(%arg0) <{ftz = false}> : (f32) -> f32
    %1 = "nvvm.sqrt.approx"(%0) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify sqrt_reject_verify_1 {
            input: r#"llvm.func @sqrt_invalid_no_rnd(%a : f32) -> f32 {
  %0 = nvvm.sqrt %a {rnd = #nvvm.fp_rnd_mode<none>} : f32
  llvm.return %0 : f32
}
"#,
            error: r#"'nvvm.sqrt' op rounding mode cannot be None"#,
        }
        reject_verify sqrt_reject_verify_2 {
            input: r#"llvm.func @sqrt_invalid_f64_ftz(%a : f64) -> f64 {
  %0 = nvvm.sqrt %a {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f64
  llvm.return %0 : f64
}
"#,
            error: r#"'nvvm.sqrt' op FTZ is not supported for f64"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for SqrtOp<'a> {}

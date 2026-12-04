#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;

/// `nvvm.divf`: Divide one value by another
///
/// Divides lhs by rhs, stores result in res (`res = lhs / rhs`).
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-div)
#[mlir::op(
    "nvvm.divf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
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
        "ftz" = C::Bool,
        "approx" = C::Bool,
        "full" = C::Bool
    ),
    types(
        "lhs" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "rhs" = Tp::Or(&[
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
pub struct DivFOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub approx: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub full: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for DivFOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            let (approx, full, rnd) = (Rules::flag(op, "approx"), Rules::flag(op, "full"), Rules::case(op, "rnd", "none"));
            if approx && full {
                return Err("'approx' and 'full' are mutually exclusive".into());
            }
            if approx || full {
                if is(FloatKind::F64) {
                    return Err("'approx' and 'full' forms are f32-only".into());
                }
                if rnd != "none" {
                    return Err("'approx' and 'full' forms do not accept a rounding mode".into());
                }
            } else if rnd == "none" {
                return Err("rounding mode cannot be None for the rounded divide".into());
            } else if is(FloatKind::F64) && Rules::flag(op, "ftz") {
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
        accept divf_accept_0 {
            input: r#"llvm.func @divf_f32(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %r2 = nvvm.divf %r1, %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %r3 = nvvm.divf %r2, %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %r4 = nvvm.divf %r3, %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %r5 = nvvm.divf %r4, %r4 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f32
  %r6 = nvvm.divf %r5, %r5 {rnd = #nvvm.fp_rnd_mode<rz>, ftz = true} : f32
  %r7 = nvvm.divf %r6, %r6 {rnd = #nvvm.fp_rnd_mode<rm>, ftz = true} : f32
  %r8 = nvvm.divf %r7, %r7 {rnd = #nvvm.fp_rnd_mode<rp>, ftz = true} : f32
  llvm.return %r8 : f32
}

llvm.func @divf_f64(%a : f64, %b : f64) -> f64 {
  %r1 = nvvm.divf %a,  %b  {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %r2 = nvvm.divf %r1, %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  %r3 = nvvm.divf %r2, %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %r4 = nvvm.divf %r3, %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  llvm.return %r4 : f64
}

llvm.func @divf_approx(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {approx = true} : f32
  %r2 = nvvm.divf %r1, %r1 {approx = true, ftz = true} : f32
  llvm.return %r2 : f32
}

llvm.func @divf_full(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {full = true} : f32
  %r2 = nvvm.divf %r1, %r1 {full = true, ftz = true} : f32
  llvm.return %r2 : f32
}
"#,
            custom: r#"module {
  llvm.func @divf_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %1 = nvvm.divf %0, %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %2 = nvvm.divf %1, %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %3 = nvvm.divf %2, %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %4 = nvvm.divf %3, %3 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %5 = nvvm.divf %4, %4 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %6 = nvvm.divf %5, %5 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %7 = nvvm.divf %6, %6 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    llvm.return %7 : f32
  }
  llvm.func @divf_f64(%arg0: f64, %arg1: f64) -> f64 {
    %0 = nvvm.divf %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %1 = nvvm.divf %0, %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    %2 = nvvm.divf %1, %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %3 = nvvm.divf %2, %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    llvm.return %3 : f64
  }
  llvm.func @divf_approx(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {approx = true} : f32
    %1 = nvvm.divf %0, %0 {approx = true, ftz = true} : f32
    llvm.return %1 : f32
  }
  llvm.func @divf_full(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {full = true} : f32
    %1 = nvvm.divf %0, %0 {ftz = true, full = true} : f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32, %arg7: f32):
    %8 = "nvvm.divf"(%arg6, %arg7) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32, f32) -> f32
    %9 = "nvvm.divf"(%8, %8) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32, f32) -> f32
    %10 = "nvvm.divf"(%9, %9) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32, f32) -> f32
    %11 = "nvvm.divf"(%10, %10) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32, f32) -> f32
    %12 = "nvvm.divf"(%11, %11) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32, f32) -> f32
    %13 = "nvvm.divf"(%12, %12) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32, f32) -> f32
    %14 = "nvvm.divf"(%13, %13) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32, f32) -> f32
    %15 = "nvvm.divf"(%14, %14) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32, f32) -> f32
    "llvm.return"(%15) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "divf_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f64, %arg5: f64):
    %4 = "nvvm.divf"(%arg4, %arg5) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f64, f64) -> f64
    %5 = "nvvm.divf"(%4, %4) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f64, f64) -> f64
    %6 = "nvvm.divf"(%5, %5) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f64, f64) -> f64
    %7 = "nvvm.divf"(%6, %6) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f64, f64) -> f64
    "llvm.return"(%7) : (f64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_approx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %2 = "nvvm.divf"(%arg2, %arg3) <{approx = true, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    %3 = "nvvm.divf"(%2, %2) <{approx = true, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_full", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.divf"(%arg0, %arg1) <{approx = false, ftz = false, full = true, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    %1 = "nvvm.divf"(%0, %0) <{approx = false, ftz = true, full = true, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify divf_reject_verify_1 {
            input: r#"llvm.func @divf_invalid_full_f64(%a : f64, %b : f64) -> f64 {
  %0 = nvvm.divf %a, %b {full = true} : f64
  llvm.return %0 : f64
}
"#,
            error: r#"'nvvm.divf' op 'approx' and 'full' forms are f32-only"#,
        }
        reject_verify divf_reject_verify_2 {
            input: r#"llvm.func @divf_invalid_approx_f64(%a : f64, %b : f64) -> f64 {
  %0 = nvvm.divf %a, %b {approx = true} : f64
  llvm.return %0 : f64
}
"#,
            error: r#"'nvvm.divf' op 'approx' and 'full' forms are f32-only"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for DivFOp<'a> {}

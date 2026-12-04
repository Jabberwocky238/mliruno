#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;
use alloc::format;

/// `nvvm.convert.f32x2.to.bf16x2`: Convert two F32 values to packed bf16x2.
///
/// Converts two F32 values to packed bf16x2 format with
/// the specified rounding mode. The `src_hi` and `src_lo` parameters
/// correspond to operands `a` and `b` in the PTX ISA, respectively.
///
/// The `random_bits` parameter is required for stochastic rounding and
/// provides the [random bits](https://docs.nvidia.com/cuda/parallel-thread-execution/#cvt-rs-rbits-layout-bf16) to be used for the conversion.
///
/// The `relu` attribute clamps negative results to 0.
///
/// The `sat` attribute determines saturation behavior.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f32x2.to.bf16x2",
    format = "$src_hi `,` $src_lo (`,` $random_bits^)? attr-dict `:` type($dst)",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "rnd" = C::DialectCases(
            "nvvm.fp_rnd_mode",
            Pick::OneOf(&[
                "none",
                "rn",
                "rm",
                "rp",
                "rz",
                "rna",
                "rs"
            ])
        ),
        "sat" = C::DialectCases(
            "nvvm.sat_mode",
            Pick::OneOf(&[
                "none",
                "satfinite",
                "sat"
            ])
        ),
        "relu" = C::Bool
    ),
    kinds(results = [K::Vector]),
    types(
        "src_hi" = Tp::Float(FloatKind::F32),
        "src_lo" = Tp::Float(FloatKind::F32),
        "random_bits" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ])
    ),
    verifier
)]
pub struct ConvertF32x2ToBF16x2Op<'a> {
    #[slot(src_hi_ty)]
    pub src_hi: ValueId,
    #[slot(src_lo_ty)]
    pub src_lo: ValueId,
    #[slot(random_bits_ty)]
    pub random_bits: Vec<ValueId>,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub src_hi_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src_lo_ty: Type<'a>,
    #[dtype(is = i32)]
    pub random_bits_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ConvertF32x2ToBF16x2Op<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            let dst = if v.ssa().name(op).ends_with("to.f16x2") { "f16x2" } else { "bf16x2" };
            let rnd = Rules::case(op, "rnd", "none");
            if !matches!(&*rnd, "rn" | "rz" | "rs") {
                return Err(format!("Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to {dst}."));
            }
            let random = v.ssa().operands(op).len() > 2;
            if rnd == "rs" && !random {
                return Err("random_bits is required for RS rounding mode.".into());
            }
            if rnd != "rs" && random {
                return Err("random_bits not supported for RN and RZ rounding modes.".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f32x2_to_bf16x2_accept_0 {
            input: r#"gpu.module @valid_f16x2_rs_sm_100a [#nvvm.target<chip = "sm_100a">] {
  func.func @convert_rs() {
    %f1 = llvm.mlir.constant(1.0 : f32) : f32
    %f2 = llvm.mlir.constant(2.0 : f32) : f32
    %rbits = llvm.mlir.constant(0x12345678 : i32) : i32
    %res = nvvm.convert.f32x2.to.f16x2 %f1, %f2, %rbits {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xf16>
    return
  }
}

gpu.module @valid_bf16x2_rs_sm_103a [#nvvm.target<chip = "sm_103a">] {
  func.func @convert_rs() {
    %f1 = llvm.mlir.constant(1.0 : f32) : f32
    %f2 = llvm.mlir.constant(2.0 : f32) : f32
    %rbits = llvm.mlir.constant(0 : i32) : i32
    %res = nvvm.convert.f32x2.to.bf16x2 %f1, %f2, %rbits {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xbf16>
    return
  }
}
"#,
            custom: r#"module {
  gpu.module @valid_f16x2_rs_sm_100a [#nvvm.target<chip = "sm_100a">] {
    func.func @convert_rs() {
      %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
      %2 = llvm.mlir.constant(305419896 : i32) : i32
      %3 = nvvm.convert.f32x2.to.f16x2 %0, %1, %2 {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xf16>
      return
    }
  }
  gpu.module @valid_bf16x2_rs_sm_103a [#nvvm.target<chip = "sm_103a">] {
    func.func @convert_rs() {
      %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
      %2 = llvm.mlir.constant(0 : i32) : i32
      %3 = nvvm.convert.f32x2.to.bf16x2 %0, %1, %2 {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xbf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "valid_f16x2_rs_sm_100a", targets = [#nvvm.target<chip = "sm_100a">]}> ({
    "func.func"() <{function_type = () -> (), sym_name = "convert_rs"}> ({
      %4 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %5 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      %6 = "llvm.mlir.constant"() <{value = 305419896 : i32}> : () -> i32
      %7 = "nvvm.convert.f32x2.to.f16x2"(%4, %5, %6) <{relu = false, rnd = #nvvm.fp_rnd_mode<rs>, sat = #nvvm.sat_mode<none>}> : (f32, f32, i32) -> vector<2xf16>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "valid_bf16x2_rs_sm_103a", targets = [#nvvm.target<chip = "sm_103a">]}> ({
    "func.func"() <{function_type = () -> (), sym_name = "convert_rs"}> ({
      %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %1 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      %2 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
      %3 = "nvvm.convert.f32x2.to.bf16x2"(%0, %1, %2) <{relu = false, rnd = #nvvm.fp_rnd_mode<rs>, sat = #nvvm.sat_mode<none>}> : (f32, f32, i32) -> vector<2xbf16>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify convert_f32x2_to_bf16x2_reject_verify_1 {
            input: r#"llvm.func @nvvm_cvt_f32x2_to_bf16x2_invalid_rounding(%a : f32, %b : f32) {
  %res = nvvm.convert.f32x2.to.bf16x2 %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xbf16>
  llvm.return
}
"#,
            error: r#"'nvvm.convert.f32x2.to.bf16x2' op Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to bf16x2."#,
        }
        reject_verify convert_f32x2_to_bf16x2_reject_verify_2 {
            input: r#"llvm.func @nvvm_cvt_f32x2_to_bf16x2_invalid_rbits_1(%a : f32, %b : f32) {
  %res = nvvm.convert.f32x2.to.bf16x2 %a, %b {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xbf16>
  llvm.return
}

llvm.func @nvvm_cvt_f32x2_to_bf16x2_invalid_rbits_2(%a : f32, %b : f32, %rbits : i32) {
  %res = nvvm.convert.f32x2.to.bf16x2 %a, %b, %rbits {rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
  llvm.return
}
"#,
            error: r#"'nvvm.convert.f32x2.to.bf16x2' op random_bits is required for RS rounding mode."#,
        }
        accept convert_f32x2_to_bf16x2_cover_0 {
            input: r#"llvm.func @convert_f32x2_to_bf16x2_rn(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.bf16x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
  %res2 = nvvm.convert.f32x2.to.bf16x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16>
  %res3 = nvvm.convert.f32x2.to.bf16x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, relu = true} : vector<2xbf16>
  %res4 = nvvm.convert.f32x2.to.bf16x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_bf16x2_rn(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.bf16x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
    %1 = nvvm.convert.f32x2.to.bf16x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16>
    %2 = nvvm.convert.f32x2.to.bf16x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
    %3 = nvvm.convert.f32x2.to.bf16x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_bf16x2_rn", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.bf16x2"(%arg0, %arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> vector<2xbf16>
    %1 = "nvvm.convert.f32x2.to.bf16x2"(%arg0, %arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> vector<2xbf16>
    %2 = "nvvm.convert.f32x2.to.bf16x2"(%arg0, %arg1) <{relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> vector<2xbf16>
    %3 = "nvvm.convert.f32x2.to.bf16x2"(%arg0, %arg1) <{relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ConvertF32x2ToBF16x2Op<'a> {}

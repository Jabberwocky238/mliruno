#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.fp8.bf16`: Scaled convert two bf16to two fp8, updating packed vector
///
/// Convert two bf16 values in `src0` to two fp8 bytes, dividing by the exponent in `scale`. The bytes are
/// packed into a 16-bit value which is inserted into `oldVdst` at the
/// `dstLoHiSel` position, with the entire updated vector being returned.
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp8.bf16",
    format = "attr-dict $src0 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("dstLoHiSel" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Float
        ],
        results = [K::Vector]
    ),
    types(
        "oldVdst" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "src0" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ])
    )
)]
pub struct CvtScaleF32PkFp8Bf16Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub src0_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_pk_fp8_bf16_upstream {
            input: r#"llvm.func @rocdl_v2f16_v2i16(%source: vector<2xf16>, %source2: vector<2xbf16>, %old: vector<2xi16>) -> vector<2xi16> {
  %c0 = llvm.mlir.constant(1.0 : f32) : f32
  %source_scaled = rocdl.cvt.scalef32.pk.fp8.f16 %source, %c0 -> %old[false] : vector<2xi16>
  %source2_scaled = rocdl.cvt.scalef32.pk.fp8.bf16 %source2, %c0 -> %old[false] : vector<2xi16>
  %source3_scaled = rocdl.cvt.scalef32.pk.bf8.f16 %source, %c0 -> %old[false] : vector<2xi16>
  %source4_scaled = rocdl.cvt.scalef32.pk.bf8.bf16 %source2, %c0 -> %old[false] : vector<2xi16>
  llvm.return %source_scaled : vector<2xi16>
}
"#,
            custom: r#"module {
  llvm.func @rocdl_v2f16_v2i16(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: vector<2xi16>) -> vector<2xi16> {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = rocdl.cvt.scalef32.pk.fp8.f16 %arg0, %0 -> %arg2[false] : vector<2xi16>
    %2 = rocdl.cvt.scalef32.pk.fp8.bf16 %arg1, %0 -> %arg2[false] : vector<2xi16>
    %3 = rocdl.cvt.scalef32.pk.bf8.f16 %arg0, %0 -> %arg2[false] : vector<2xi16>
    %4 = rocdl.cvt.scalef32.pk.bf8.bf16 %arg1, %0 -> %arg2[false] : vector<2xi16>
    llvm.return %1 : vector<2xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi16> (vector<2xf16>, vector<2xbf16>, vector<2xi16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_v2f16_v2i16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: vector<2xi16>):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "rocdl.cvt.scalef32.pk.fp8.f16"(%arg2, %arg0, %0) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xf16>, f32) -> vector<2xi16>
    %2 = "rocdl.cvt.scalef32.pk.fp8.bf16"(%arg2, %arg1, %0) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xbf16>, f32) -> vector<2xi16>
    %3 = "rocdl.cvt.scalef32.pk.bf8.f16"(%arg2, %arg0, %0) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xf16>, f32) -> vector<2xi16>
    %4 = "rocdl.cvt.scalef32.pk.bf8.bf16"(%arg2, %arg1, %0) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xbf16>, f32) -> vector<2xi16>
    "llvm.return"(%1) : (vector<2xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

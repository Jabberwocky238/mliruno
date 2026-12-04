#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.bf8.f32`: Scaled convert two f32 to two bf8, updating packed vector
///
/// Convert two f32 values in `src0` and `src1` to two bf8 bytes,
/// dividing by the exponent in `scale`. The bytes are packed into
/// a 16-bit value which is inserted into `oldVdst` at the `dstLoHiSel`
/// position, with the entire updated vector being returned.
#[mlir::op(
    "rocdl.cvt.scalef32.pk.bf8.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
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
            K::Float,
            K::Float,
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
        "src0" = Tp::Float(FloatKind::F32),
        "src1" = Tp::Float(FloatKind::F32),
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
pub struct CvtScaleF32PkBf8F32Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_pk_bf8_f32_upstream {
            input: r#"llvm.func @rocdl_8bit_packed_v2i16(%sourceA: f32, %sourceB: f32, %old: vector<2xi16>) -> vector<2xi16> {
  %c0 = llvm.mlir.constant(1.0 : f32) : f32
  %source_scaled = rocdl.cvt.scalef32.pk.fp8.f32 %sourceA, %sourceB, %c0 -> %old[false] : vector<2xi16>
  %source2_scaled = rocdl.cvt.scalef32.pk.bf8.f32 %sourceA, %sourceB, %c0 -> %old[false] : vector<2xi16>
  llvm.return %source_scaled : vector<2xi16>
}
"#,
            custom: r#"module {
  llvm.func @rocdl_8bit_packed_v2i16(%arg0: f32, %arg1: f32, %arg2: vector<2xi16>) -> vector<2xi16> {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = rocdl.cvt.scalef32.pk.fp8.f32 %arg0, %arg1, %0 -> %arg2[false] : vector<2xi16>
    %2 = rocdl.cvt.scalef32.pk.bf8.f32 %arg0, %arg1, %0 -> %arg2[false] : vector<2xi16>
    llvm.return %1 : vector<2xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi16> (f32, f32, vector<2xi16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_8bit_packed_v2i16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<2xi16>):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "rocdl.cvt.scalef32.pk.fp8.f32"(%arg2, %arg0, %arg1, %0) <{dstLoHiSel = false}> : (vector<2xi16>, f32, f32, f32) -> vector<2xi16>
    %2 = "rocdl.cvt.scalef32.pk.bf8.f32"(%arg2, %arg0, %arg1, %0) <{dstLoHiSel = false}> : (vector<2xi16>, f32, f32, f32) -> vector<2xi16>
    "llvm.return"(%1) : (vector<2xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

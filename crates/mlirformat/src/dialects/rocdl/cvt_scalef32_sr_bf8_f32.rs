#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.bf8.f32`: Scaled convert f32to bf8 with stochiastic rounding, updating packed vector
///
/// Convert a f32 value in `src0` to a bf8 bytes, dividing by the exponent in `scale` and using `seed`
/// for stochiastic rounding. Place the resulting byte in the
/// `dstSelIndex`th bit of `oldVdst` and return the entire packed vector,
/// which is stored as an `i32`.
#[mlir::op(
    "rocdl.cvt.scalef32.sr.bf8.f32",
    format = "attr-dict $src0 `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("dstSelIndex" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Integer,
            K::Float,
            K::Integer,
            K::Float
        ],
        results = [K::Integer]
    ),
    types(
        "oldVdst" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src0" = Tp::Float(FloatKind::F32),
        "seed" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CvtScaleF32SrBf8F32Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstSelIndex", int = "i32")]
    pub dst_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_sr_bf8_f32_written {
            input: r#"func.func @f(%a0: i32, %a1: f32, %a2: i32, %a3: f32) {
  %r = "rocdl.cvt.scalef32.sr.bf8.f32"(%a0, %a1, %a2, %a3) <{dstSelIndex = 0 : i32}> : (i32, f32, i32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: f32, %arg2: i32, %arg3: f32) {
    %0 = rocdl.cvt.scalef32.sr.bf8.f32 %arg1, %arg2, %arg3 -> %arg0[0] : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, f32, i32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: i32, %arg3: f32):
    %0 = "rocdl.cvt.scalef32.sr.bf8.f32"(%arg0, %arg1, %arg2, %arg3) <{dstSelIndex = 0 : i32}> : (i32, f32, i32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

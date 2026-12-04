#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x2.to.f4x2`: Convert a pair of float inputs to f4x2
///
/// This Op converts each of the given float inputs to the specified fp4 type.
/// The result `dst` is returned as an i8 type where the converted values are
/// packed such that the value converted from `a` is stored in the upper 4 bits
/// of `dst` and the value converted from `b` is stored in the lower 4 bits of
/// `dst`.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f32x2.to.f4x2",
    format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`",
    results(dst),
    ods(
        "relu" = C::Bool,
        "dstTy" = C::Type(None)
    ),
    kinds(
        operands = [
            K::Float,
            K::Float
        ],
        results = [K::Integer]
    ),
    types(
        "a" = Tp::Float(FloatKind::F32),
        "b" = Tp::Float(FloatKind::F32),
        "dst" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        )
    )
)]
pub struct ConvertF32x2ToF4x2Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    #[dtype(is = f32)]
    pub a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub b_ty: Type<'a>,
    #[dtype(is = i8)]
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f32x2_to_f4x2_accept_0 {
            input: r#"llvm.func @convert_f32x2_to_f4x2_e2m1(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f4x2 %srcA, %srcB : i8 (f4E2M1FN)
  %res2 = nvvm.convert.f32x2.to.f4x2 %srcA, %srcB {relu = true} : i8 (f4E2M1FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_f4x2_e2m1(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f4x2 %arg0, %arg1 : i8(f4E2M1FN)
    %1 = nvvm.convert.f32x2.to.f4x2 %arg0, %arg1 {relu = true} : i8(f4E2M1FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f4x2_e2m1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.f4x2"(%arg0, %arg1) <{dstTy = f4E2M1FN, relu = false}> : (f32, f32) -> i8
    %1 = "nvvm.convert.f32x2.to.f4x2"(%arg0, %arg1) <{dstTy = f4E2M1FN, relu = true}> : (f32, f32) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

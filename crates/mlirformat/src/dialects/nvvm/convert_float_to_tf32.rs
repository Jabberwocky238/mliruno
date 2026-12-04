#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.float.to.tf32`: Convert the given float input to TF32
///
/// This Op converts the given f32 input to tf32.
/// The result `res` is represented as an i32 type.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction. The `rnd` and `sat` attributes specify the
/// the rounding and saturation modes respectively.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.float.to.tf32",
    format = "$src attr-dict",
    results(res),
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
    kinds(
        operands = [K::Float],
        results = [K::Integer]
    ),
    types(
        "src" = Tp::Float(FloatKind::F32),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct ConvertFloatToTF32Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_float_to_tf32_upstream {
            input: r#"llvm.func @convert_float_to_tf32_rn(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rn>}
  llvm.return %res : i32
}
"#,
            custom: r#"module {
  llvm.func @convert_float_to_tf32_rn(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>}
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rn", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.convert.float.to.tf32"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

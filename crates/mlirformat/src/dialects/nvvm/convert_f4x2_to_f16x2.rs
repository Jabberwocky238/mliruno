#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f4x2.to.f16x2`: Convert a pair of f4 inputs to f16x2
///
/// This Op converts the given f4 inputs in a packed i8 to f16.
///
/// The result `dst` is represented as a vector of f16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f4x2.to.f16x2",
    format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)",
    results(dst),
    ods("relu" = C::Bool),
    kinds(
        operands = [K::Integer],
        results = [K::Vector]
    ),
    types(
        "src" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "srcType" = Tp::Float(FloatKind::F4E2M1FN),
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ])
    )
)]
pub struct ConvertF4x2ToF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = i8)]
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f4x2_to_f16x2_accept_0 {
            input: r#"llvm.func @convert_f4x2_to_f16x2(%src : i8) {
  %res1 = nvvm.convert.f4x2.to.f16x2 %src : i8 (f4E2M1FN)-> vector<2xf16>
  %res2 = nvvm.convert.f4x2.to.f16x2 %src {relu = true} : i8 (f4E2M1FN)-> vector<2xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f4x2_to_f16x2(%arg0: i8) {
    %0 = nvvm.convert.f4x2.to.f16x2 %arg0 : i8(f4E2M1FN) -> vector<2xf16>
    %1 = nvvm.convert.f4x2.to.f16x2 %arg0 {relu = true} : i8(f4E2M1FN) -> vector<2xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i8)>, linkage = #llvm.linkage<external>, sym_name = "convert_f4x2_to_f16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i8):
    %0 = "nvvm.convert.f4x2.to.f16x2"(%arg0) <{relu = false, srcType = f4E2M1FN}> : (i8) -> vector<2xf16>
    %1 = "nvvm.convert.f4x2.to.f16x2"(%arg0) <{relu = true, srcType = f4E2M1FN}> : (i8) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

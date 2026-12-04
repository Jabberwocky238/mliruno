#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.f4x2`: Convert an bf16x2 input to f4x2
///
/// This Op converts each of the given BF16 inputs in an bf16x2 vector to the specified fp4 type.
/// The result `dst` is returned as an i8 type where the converted values are
/// packed such that the value converted from the first element of `a` is
/// stored in the lower 4 bits of `dst` and the value converted from the second
/// element of `a` is stored in the upper 4 bits of `dst`.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
#[mlir::op(
    "nvvm.convert.bf16x2.to.f4x2",
    format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    results(dst),
    ods("relu" = C::Bool),
    kinds(
        operands = [K::Vector],
        results = [K::Integer]
    ),
    types(
        "src" = Tp::And(&[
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
        ]),
        "dstTy" = Tp::Float(FloatKind::F4E2M1FN),
        "dst" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        )
    )
)]
pub struct ConvertBF16x2ToF4x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = i8)]
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_bf16x2_to_f4x2_accept_0 {
            input: r#"llvm.func @convert_bf16x2_to_f4x2(%srcA : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f4x2 %srcA : vector<2xbf16> -> i8 (f4E2M1FN)
  %res2 = nvvm.convert.bf16x2.to.f4x2 %srcA {relu = true} : vector<2xbf16> -> i8 (f4E2M1FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_f4x2(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f4x2 %arg0 : vector<2xbf16> -> i8(f4E2M1FN)
    %1 = nvvm.convert.bf16x2.to.f4x2 %arg0 {relu = true} : vector<2xbf16> -> i8(f4E2M1FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f4x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>):
    %0 = "nvvm.convert.bf16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = false}> : (vector<2xbf16>) -> i8
    %1 = "nvvm.convert.bf16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = true}> : (vector<2xbf16>) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify convert_bf16x2_to_f4x2_reject_verify_1 {
            input: r#"llvm.func @convert_bf16x2_to_f4x2_invalid_type(%src : vector<2xbf16>) {
  %res = nvvm.convert.bf16x2.to.f4x2 %src : vector<2xbf16> -> i8 (f8E4M3FN)
  llvm.return
}
"#,
            error: r#"'nvvm.convert.bf16x2.to.f4x2' op attribute 'dstTy' failed to satisfy constraint: type attribute of f4E2M1FN type"#,
        }
    }
}

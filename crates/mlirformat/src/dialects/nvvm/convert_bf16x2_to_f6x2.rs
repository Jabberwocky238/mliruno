#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.f6x2`: Convert an bf16x2 input to f6x2
///
/// This Op converts each of the given BF16 inputs in an bf16x2 vector to the specified fp6 type. The result `dst` is
/// represented either as an i16 type or as a vector of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from the first element of `a` is stored in the
/// lower 8 bits of `dst` with 2 MSB bits padded with zeros and the value
/// converted from the second element of `a` is stored in the upper 8 bits of
/// `dst` with 2 MSB bits padded with zeros.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector with 2 MSB bits padded with zeros.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
#[mlir::op(
    "nvvm.convert.bf16x2.to.f6x2",
    format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    results(dst),
    ods("relu" = C::Bool),
    kinds(operands = [K::Vector]),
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
        "dstTy" = Tp::Or(&[
            Tp::Float(FloatKind::F6E2M3FN),
            Tp::Float(FloatKind::F6E3M2FN)
        ]),
        "dst" = Tp::Or(&[
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    )
)]
pub struct ConvertBF16x2ToF6x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_bf16x2_to_f6x2_accept_0 {
            input: r#"llvm.func @convert_bf16x2_to_fp6x2_e2m3(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> i16 (f6E2M3FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA {relu = true} : vector<2xbf16> -> i16 (f6E2M3FN)
  llvm.return
}

llvm.func @convert_bf16x2_to_fp6x2_e3m2(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> i16 (f6E3M2FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA {relu = true} : vector<2xbf16> -> i16 (f6E3M2FN)
  llvm.return
}

llvm.func @convert_bf16x2_to_fp6x2_vector(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> vector<2xi8> (f6E2M3FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> vector<2xi8> (f6E3M2FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_fp6x2_e2m3(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> i16(f6E2M3FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 {relu = true} : vector<2xbf16> -> i16(f6E2M3FN)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_fp6x2_e3m2(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> i16(f6E3M2FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 {relu = true} : vector<2xbf16> -> i16(f6E3M2FN)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_fp6x2_vector(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>(f6E2M3FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>(f6E3M2FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: vector<2xbf16>, %arg5: i16):
    %4 = "nvvm.convert.bf16x2.to.f6x2"(%arg4) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xbf16>) -> i16
    %5 = "nvvm.convert.bf16x2.to.f6x2"(%arg4) <{dstTy = f6E2M3FN, relu = true}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xbf16>, %arg3: i16):
    %2 = "nvvm.convert.bf16x2.to.f6x2"(%arg2) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xbf16>) -> i16
    %3 = "nvvm.convert.bf16x2.to.f6x2"(%arg2) <{dstTy = f6E3M2FN, relu = true}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>, %arg1: i16):
    %0 = "nvvm.convert.bf16x2.to.f6x2"(%arg0) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    %1 = "nvvm.convert.bf16x2.to.f6x2"(%arg0) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify convert_bf16x2_to_f6x2_reject_verify_1 {
            input: r#"llvm.func @convert_bf16x2_to_f6x2_invalid_type(%src : vector<2xbf16>) {
  %res = nvvm.convert.bf16x2.to.f6x2 %src : vector<2xbf16> -> vector<2xi8> (f8E4M3FN)
  llvm.return
}
"#,
            error: r#"'nvvm.convert.bf16x2.to.f6x2' op attribute 'dstTy' failed to satisfy constraint: type attribute of f6E2M3FN type or f6E3M2FN type"#,
        }
    }
}

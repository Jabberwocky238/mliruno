#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f16x2.to.f8x2`: Convert an f16x2 input to f8x2
///
/// This Op converts the given f16 inputs in an f16x2 vector to the specified
/// f8 type.
/// The result `dst` is represented as an i16 type or as a vector
/// of two i8 types.
/// If `dst` is returned as an i16 type, the converted values from `a`
/// are packed such that the value converted from the first element of `a`
/// is stored in the upper 8 bits of `dst` and the value converted from the
/// second element of `a` is stored in the lower 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f16x2.to.f8x2",
    format = "$a attr-dict `:` type($a) `->` type($dst) `(` $dstTy `)`",
    results(dst),
    ods(
        "relu" = C::Bool,
        "dstTy" = C::Type(None)
    ),
    kinds(operands = [K::Vector]),
    types(
        "a" = Tp::And(&[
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
pub struct ConvertF16x2ToF8x2Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f16x2_to_f8x2_accept_0 {
            input: r#"llvm.func @convert_f16x2_to_f8x2_e4m3(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> i16 (f8E4M3FN)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src {relu = true} : vector<2xf16> -> i16 (f8E4M3FN)
  llvm.return
}

llvm.func @convert_f16x2_to_f8x2_e5m2(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> i16 (f8E5M2)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src {relu = true} : vector<2xf16> -> i16 (f8E5M2)
  llvm.return
}

llvm.func @convert_f16x2_to_f8x2_vector_return(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> vector<2xi8> (f8E4M3FN)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> vector<2xi8> (f8E5M2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f16x2_to_f8x2_e4m3(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> i16(f8E4M3FN)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 {relu = true} : vector<2xf16> -> i16(f8E4M3FN)
    llvm.return
  }
  llvm.func @convert_f16x2_to_f8x2_e5m2(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> i16(f8E5M2)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 {relu = true} : vector<2xf16> -> i16(f8E5M2)
    llvm.return
  }
  llvm.func @convert_f16x2_to_f8x2_vector_return(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> vector<2xi8>(f8E4M3FN)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> vector<2xi8>(f8E5M2)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xf16>):
    %4 = "nvvm.convert.f16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = false}> : (vector<2xf16>) -> i16
    %5 = "nvvm.convert.f16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xf16>):
    %2 = "nvvm.convert.f16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = false}> : (vector<2xf16>) -> i16
    %3 = "nvvm.convert.f16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_vector_return", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>):
    %0 = "nvvm.convert.f16x2.to.f8x2"(%arg0) <{dstTy = f8E4M3FN, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    %1 = "nvvm.convert.f16x2.to.f8x2"(%arg0) <{dstTy = f8E5M2, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

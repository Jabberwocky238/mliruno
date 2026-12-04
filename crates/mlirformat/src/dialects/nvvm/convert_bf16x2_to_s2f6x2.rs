#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.s2f6x2`: Convert a pair of BF16 inputs to S2F6x2
///
/// This Op converts each of the given BF16 inputs in a bf16x2 vector to the
/// S2F6x2 type. The result `dst` can be either a packed i16 type or a vector
/// of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from the first element of `a` is stored in the
/// lower 8 bits of `dst` and the value converted from the second element of
/// `a` is stored in the upper 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `relu` attribute, when set, lowers to the '.relu' variant
/// of the cvt instruction.
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.bf16x2.to.s2f6x2",
    format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)",
    results(dst),
    ods("relu" = C::Bool),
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
        "scaleFactor" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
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
pub struct ConvertBF16x2ToS2F6x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_bf16x2_to_s2f6x2_upstream {
            input: r#"llvm.func @convert_bf16x2_to_s2f6x2_vector(%srcA : vector<2xbf16>) -> vector<2xi8> {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA : vector<2xbf16> -> vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_s2f6x2_vector(%arg0: vector<2xbf16>) -> vector<2xi8> {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>):
    %0 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg0) <{relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"(%0) : (vector<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_bf16x2_to_s2f6x2_cover_0 {
            input: r#"llvm.func @convert_bf16x2_to_s2f6x2_vector_scale(%srcA : vector<2xbf16>, %scale : i16) -> vector<2xi8> {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA, %scale : vector<2xbf16> -> vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}

// 1. no relu, no scale, no satfinite
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_s2f6x2_vector_scale(%arg0: vector<2xbf16>, %arg1: i16) -> vector<2xi8> {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0, %arg1 : vector<2xbf16> -> vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>, %arg1: i16):
    %0 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg0, %arg1) <{relu = false}> : (vector<2xbf16>, i16) -> vector<2xi8>
    "llvm.return"(%0) : (vector<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

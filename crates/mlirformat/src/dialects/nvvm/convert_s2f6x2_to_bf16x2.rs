#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.s2f6x2.to.bf16x2`: Convert s2f6x2 to bf16x2
///
/// This Op converts a pair of s2f6x2 inputs to bf16x2 type. The result `dst`
/// is represented as a vector of two bf16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant
/// of the cvt instruction.
///
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.s2f6x2.to.bf16x2",
    format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)",
    results(dst),
    ods(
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
    kinds(results = [K::Vector]),
    types(
        "src" = Tp::And(&[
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
        ]),
        "scaleFactor" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "dst" = Tp::And(&[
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
        ])
    )
)]
pub struct ConvertS2F6x2ToBF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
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
        accept convert_s2f6x2_to_bf16x2_upstream {
            input: r#"llvm.func @convert_s2f6x2_to_bf16x2(%src : vector<2xi8>) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 2. relu, no scale, no satfinite
"#,
            custom: r#"module {
  llvm.func @convert_s2f6x2_to_bf16x2(%arg0: vector<2xi8>) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0 : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>):
    %0 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"(%0) : (vector<2xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_s2f6x2_to_bf16x2_cover_0 {
            input: r#"llvm.func @convert_s2f6x2_to_bf16x2_scale(%src : vector<2xi8>, %scale : i16) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src, %scale : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 4. relu, with scale, no satfinite
"#,
            custom: r#"module {
  llvm.func @convert_s2f6x2_to_bf16x2_scale(%arg0: vector<2xi8>, %arg1: i16) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0, %arg1 : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>, %arg1: i16):
    %0 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"(%0) : (vector<2xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

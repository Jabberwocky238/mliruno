#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f4x2.to.bf16x2`: Convert a pair of f4 inputs to bf16x2
///
/// This Op converts the given f4 inputs in a packed i8 to bf16.
///
/// The result `dst` is represented as a vector of bf16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// The `sat` attribute specifies the saturation mode.
///
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
///
///
/// Example:
///
/// ```mlir
/// // Basic conversion; the f4x2 source is packed in a single i8.
/// %res1 = nvvm.convert.f4x2.to.bf16x2 %src
///     : i8 (f4E2M1FN) -> vector<2xbf16>
///
/// // Conversion with relu and saturation.
/// %res2 = nvvm.convert.f4x2.to.bf16x2 %src
///     {relu = true, sat = #nvvm.sat_mode<satfinite>}
///     : i8 (f4E2M1FN) -> vector<2xbf16>
///
/// // Conversion with a packed ue8m0 scale-factor.
/// %res3 = nvvm.convert.f4x2.to.bf16x2 %src, %scaleFactor
///     : i8 (f4E2M1FN) -> vector<2xbf16>
/// ```
#[mlir::op(
    "nvvm.convert.f4x2.to.bf16x2",
    format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)",
    results(dst),
    ods(
        "sat" = C::DialectCases(
            "nvvm.sat_mode",
            Pick::OneOf(&[
                "none",
                "satfinite"
            ])
        ),
        "relu" = C::Bool
    ),
    kinds(results = [K::Vector]),
    types(
        "src" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "scaleFactor" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "srcType" = Tp::Float(FloatKind::F4E2M1FN),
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
pub struct ConvertF4x2ToBF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = i8)]
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f4x2_to_bf16x2_accept_0 {
            input: r#"llvm.func @convert_f4x2_to_bf16x2(%src : i8, %scale_factor : i16) {
  %res1 = nvvm.convert.f4x2.to.bf16x2 %src : i8 (f4E2M1FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f4x2.to.bf16x2 %src {relu = true} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f4x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f4x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f4x2.to.bf16x2 %src, %scale_factor : i8 (f4E2M1FN) -> vector<2xbf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f4x2_to_bf16x2(%arg0: i8, %arg1: i16) {
    %0 = nvvm.convert.f4x2.to.bf16x2 %arg0 : i8(f4E2M1FN) -> vector<2xbf16>
    %1 = nvvm.convert.f4x2.to.bf16x2 %arg0 {relu = true} : i8(f4E2M1FN) -> vector<2xbf16>
    %2 = nvvm.convert.f4x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : i8(f4E2M1FN) -> vector<2xbf16>
    %3 = nvvm.convert.f4x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : i8(f4E2M1FN) -> vector<2xbf16>
    %4 = nvvm.convert.f4x2.to.bf16x2 %arg0, %arg1 : i8(f4E2M1FN) -> vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i8, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f4x2_to_bf16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i8, %arg1: i16):
    %0 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %1 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %2 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %3 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %4 = "nvvm.convert.f4x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

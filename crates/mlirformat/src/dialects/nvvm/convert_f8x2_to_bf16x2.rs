#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f8x2.to.bf16x2`: Convert a pair of f8 inputs to bf16x2
///
/// This Op converts the given f8 inputs in a i8x2 vector to bf16.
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
/// // Basic conversion from f8E4M3FN.
/// %res1 = nvvm.convert.f8x2.to.bf16x2 %src
///     : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
///
/// // Conversion from f8E5M2 with relu and saturation.
/// %res2 = nvvm.convert.f8x2.to.bf16x2 %src
///     {relu = true, sat = #nvvm.sat_mode<satfinite>}
///     : vector<2xi8> (f8E5M2) -> vector<2xbf16>
///
/// // Conversion with a packed ue8m0 scale-factor.
/// %res3 = nvvm.convert.f8x2.to.bf16x2 %src, %scaleFactor
///     : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
/// ```
#[mlir::op(
    "nvvm.convert.f8x2.to.bf16x2",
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
        "srcType" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2)
        ]),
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
pub struct ConvertF8x2ToBF16x2Op<'a> {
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
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f8x2_to_bf16x2_accept_0 {
            input: r#"llvm.func @convert_f8x2_to_bf16x2_ue8m0(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E8M0FNU)-> vector<2xbf16>
  llvm.return
}

llvm.func @convert_f8x2_to_bf16x2_e4m3(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f8x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f8x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  llvm.return
}

llvm.func @convert_f8x2_to_bf16x2_e5m2(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res2 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res3 = nvvm.convert.f8x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res4 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res5 = nvvm.convert.f8x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f8x2_to_bf16x2_ue8m0(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E8M0FNU) -> vector<2xbf16>
    llvm.return
  }
  llvm.func @convert_f8x2_to_bf16x2_e4m3(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %1 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %2 = nvvm.convert.f8x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %3 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %4 = nvvm.convert.f8x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    llvm.return
  }
  llvm.func @convert_f8x2_to_bf16x2_e5m2(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %1 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %2 = nvvm.convert.f8x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %3 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %4 = nvvm.convert.f8x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_ue8m0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: vector<2xi8>):
    %10 = "nvvm.convert.f8x2.to.bf16x2"(%arg4) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E8M0FNU}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xi8>, %arg3: i16):
    %5 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %6 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %7 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %8 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %9 = "nvvm.convert.f8x2.to.bf16x2"(%arg2, %arg3) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>, %arg1: i16):
    %0 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %1 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %2 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %3 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %4 = "nvvm.convert.f8x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f6x2.to.f16x2`: Convert a pair of f6 inputs to f16x2
///
/// This Op converts the given f6 inputs in a i8x2 vector to f16.
///
/// The result `dst` is represented as a vector of f16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f6x2.to.f16x2",
    format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)",
    results(dst),
    ods("relu" = C::Bool),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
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
        "srcType" = Tp::Or(&[
            Tp::Float(FloatKind::F6E2M3FN),
            Tp::Float(FloatKind::F6E3M2FN)
        ]),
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
pub struct ConvertF6x2ToF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f6x2_to_f16x2_accept_0 {
            input: r#"llvm.func @convert_f6x2_to_f16x2_e2m3(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f6x2.to.f16x2 %src : vector<2xi8> (f6E2M3FN)-> vector<2xf16>
  %res2 = nvvm.convert.f6x2.to.f16x2 %src {relu = true} : vector<2xi8> (f6E2M3FN)-> vector<2xf16>
  llvm.return
}

llvm.func @convert_f6x2_to_f16x2_e3m2(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f6x2.to.f16x2 %src : vector<2xi8> (f6E3M2FN)-> vector<2xf16>
  %res2 = nvvm.convert.f6x2.to.f16x2 %src {relu = true} : vector<2xi8> (f6E3M2FN)-> vector<2xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f6x2_to_f16x2_e2m3(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f6x2.to.f16x2 %arg0 : vector<2xi8>(f6E2M3FN) -> vector<2xf16>
    %1 = nvvm.convert.f6x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f6E2M3FN) -> vector<2xf16>
    llvm.return
  }
  llvm.func @convert_f6x2_to_f16x2_e3m2(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f6x2.to.f16x2 %arg0 : vector<2xi8>(f6E3M2FN) -> vector<2xf16>
    %1 = nvvm.convert.f6x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f6E3M2FN) -> vector<2xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_f16x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xi8>):
    %2 = "nvvm.convert.f6x2.to.f16x2"(%arg1) <{relu = false, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xf16>
    %3 = "nvvm.convert.f6x2.to.f16x2"(%arg1) <{relu = true, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_f16x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>):
    %0 = "nvvm.convert.f6x2.to.f16x2"(%arg0) <{relu = false, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xf16>
    %1 = "nvvm.convert.f6x2.to.f16x2"(%arg0) <{relu = true, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

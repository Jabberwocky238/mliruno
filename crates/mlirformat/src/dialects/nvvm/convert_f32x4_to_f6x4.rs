#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x4.to.f6x4`: Convert vector<4xf32> to packed f6x4 with stochastic rounding (.rs) and satfinite
///
/// Converts a vector<4xf32> to packed f6x4 format using
/// stochastic rounding (.rs) mode with SATFINITE saturation. Randomness is
/// provided by the `rbits` parameter. The `dstTy` attribute specifies the
/// target floating-point format. The `relu` attribute clamps negative results to 0.
///
/// Note: These operations always use RS rounding mode and SATFINITE saturation mode.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op(
    "nvvm.convert.f32x4.to.f6x4",
    format = "$src `,` $rbits attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        NVVMRequiresSM = [
            1003,
            1033
        ]
    ),
    effects(),
    ods(
        "relu" = C::Bool,
        "dstTy" = C::Type(None)
    ),
    kinds(
        operands = [
            K::Vector,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "src" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "rbits" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "dst" = Tp::And(&[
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
                4
            )
        ])
    )
)]
pub struct ConvertF32x4ToF6x4Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(rbits_ty)]
    pub rbits: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub rbits_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f32x4_to_f6x4_accept_0 {
            input: r#"llvm.func @convert_f32x4_to_f6x4_e2m3_rs(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f6E2M3FN)
  llvm.return %res : vector<4xi8>
}

llvm.func @convert_f32x4_to_f6x4_e2m3_rs_relu(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits {relu = true} : vector<4xf32> -> vector<4xi8> (f6E2M3FN)
  llvm.return %res : vector<4xi8>
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x4_to_f6x4_e2m3_rs(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 : vector<4xf32> -> vector<4xi8>(f6E2M3FN)
    llvm.return %0 : vector<4xi8>
  }
  llvm.func @convert_f32x4_to_f6x4_e2m3_rs_relu(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 {relu = true} : vector<4xf32> -> vector<4xi8>(f6E2M3FN)
    llvm.return %0 : vector<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e2m3_rs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: i32):
    %1 = "nvvm.convert.f32x4.to.f6x4"(%arg2, %arg3) <{dstTy = f6E2M3FN, relu = false}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%1) : (vector<4xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e2m3_rs_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvvm.convert.f32x4.to.f6x4"(%arg0, %arg1) <{dstTy = f6E2M3FN, relu = true}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%0) : (vector<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_f32x4_to_f6x4_accept_1 {
            input: r#"llvm.func @convert_f32x4_to_f6x4_e3m2_rs(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f6E3M2FN)
  llvm.return %res : vector<4xi8>
}

llvm.func @convert_f32x4_to_f6x4_e3m2_rs_relu(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits {relu = true} : vector<4xf32> -> vector<4xi8> (f6E3M2FN)
  llvm.return %res : vector<4xi8>
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x4_to_f6x4_e3m2_rs(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 : vector<4xf32> -> vector<4xi8>(f6E3M2FN)
    llvm.return %0 : vector<4xi8>
  }
  llvm.func @convert_f32x4_to_f6x4_e3m2_rs_relu(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 {relu = true} : vector<4xf32> -> vector<4xi8>(f6E3M2FN)
    llvm.return %0 : vector<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e3m2_rs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: i32):
    %1 = "nvvm.convert.f32x4.to.f6x4"(%arg2, %arg3) <{dstTy = f6E3M2FN, relu = false}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%1) : (vector<4xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e3m2_rs_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvvm.convert.f32x4.to.f6x4"(%arg0, %arg1) <{dstTy = f6E3M2FN, relu = true}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%0) : (vector<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

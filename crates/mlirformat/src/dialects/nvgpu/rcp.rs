#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.rcp`: The reciprocal calculation for vector types
///
/// Reciprocal calculation for `vector` types using `nvvm.rcp` OPs.
///
/// Currently, only the `approx` rounding mode and `ftz` are supported, and only for the `f32` type.
///
/// The input and output must be of the same vector type and shape.
#[mlir::op(
    "nvgpu.rcp",
    format = "$in attr-dict `:` type($out)",
    results(out),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods(
        "rounding" = C::DialectCases(
            "nvvm.fp_rnd_mode",
            Pick::OneOf(&[
                "none",
                "rn",
                "rm",
                "rp",
                "rz",
                "rna",
                "rs"
            ])
        ),
        "approx" = C::Bool,
        "ftz" = C::Bool
    ),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "in" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        "out" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ])
    )
)]
pub struct RcpOp<'a> {
    #[slot(out, name = "in")]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rounding: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub approx: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub out: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rcp_upstream {
            input: r#"!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token
!tensorMap1d = !nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!tensorMap2d = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>,       swizzle=swizzle_32b, l2promo = none,        oob = zero, interleave = none>
!tensorMap3d = !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32,3>,     swizzle=swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
!tensorMap4d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32,3>,   swizzle=swizzle_128b,l2promo = l2promo_128b,oob = zero, interleave = none>
!tensorMap5d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32,3>, swizzle=none,        l2promo = none,        oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tensorMap1dgpuspace = !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, strided<[64, 1], offset: 8192>, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!tensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16,3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>
func.func @rcp_approx_ftz_f32(%in: vector<32x16xf32>) {
  %out = nvgpu.rcp %in {approx = true, ftz = true} : vector<32x16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @rcp_approx_ftz_f32(%arg0: vector<32x16xf32>) {
    %0 = nvgpu.rcp %arg0 {approx = true, ftz = true} : vector<32x16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32x16xf32>) -> (), sym_name = "rcp_approx_ftz_f32"}> ({
  ^bb0(%arg0: vector<32x16xf32>):
    %0 = "nvgpu.rcp"(%arg0) <{approx = true, ftz = true, rounding = #nvvm.fp_rnd_mode<none>}> : (vector<32x16xf32>) -> vector<32x16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

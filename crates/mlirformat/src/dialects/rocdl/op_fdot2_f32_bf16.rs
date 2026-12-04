#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Packed intra-lane dot-product with optional result clamping (`clamp`).
/// Computes `res = sum_i a[i]*b[i] + c`, where `a` and `b` hold packed
/// 4/8/16-bit data (for `dot2`,`dot4`,`dot8`).
///
/// Example:
/// ```mlir
/// %r = rocdl.fdot2.f32.bf16 %a, %b, %c {clamp = true} :
///      (vector<2xbf16>, vector<2xbf16>, f32) -> f32
/// ```
#[mlir::op(
    "rocdl.fdot2.f32.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("clamp" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Any
    ]),
    types(
        "a" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "b" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "c" = Tp::Float(FloatKind::F32),
        "res" = Tp::Float(FloatKind::F32)
    )
)]
pub struct fdot2_f32_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
    #[dtype(is = "vector<2xbf16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub b_ty: Type<'a>,
    #[dtype(is = f32)]
    pub c_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fdot2_f32_bf16_accept_0 {
            input: r#"llvm.func @rocdl_dot_fdot2_family(%v2f16: vector<2xf16>, %v2bf16: vector<2xbf16>,
                                  %f16: f16, %bf16: bf16, %f32: f32) -> f32 {
  %r0 = rocdl.fdot2 %v2f16, %v2f16, %f32 : (vector<2xf16>, vector<2xf16>, f32) -> f32
  %r0c = rocdl.fdot2 %v2f16, %v2f16, %f32 {clamp = true} : (vector<2xf16>, vector<2xf16>, f32) -> f32

  %r1 = rocdl.fdot2.f32.bf16 %v2bf16, %v2bf16, %f32 : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
  %r1c = rocdl.fdot2.f32.bf16 %v2bf16, %v2bf16, %f32 {clamp = true} : (vector<2xbf16>, vector<2xbf16>, f32) -> f32

  %r3 = rocdl.fdot2.f16.f16 %v2f16, %v2f16, %f16 : (vector<2xf16>, vector<2xf16>, f16) -> f16

  %r4 = rocdl.fdot2.bf16.bf16 %v2bf16, %v2bf16, %bf16 : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16

  llvm.return %r0 : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_fdot2_family(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: f16, %arg3: bf16, %arg4: f32) -> f32 {
    %0 = rocdl.fdot2 %arg0, %arg0, %arg4 : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %1 = rocdl.fdot2 %arg0, %arg0, %arg4 {clamp = true} : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %2 = rocdl.fdot2.f32.bf16 %arg1, %arg1, %arg4 : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %3 = rocdl.fdot2.f32.bf16 %arg1, %arg1, %arg4 {clamp = true} : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %4 = rocdl.fdot2.f16.f16 %arg0, %arg0, %arg2 : (vector<2xf16>, vector<2xf16>, f16) -> f16
    %5 = rocdl.fdot2.bf16.bf16 %arg1, %arg1, %arg3 : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (vector<2xf16>, vector<2xbf16>, f16, bf16, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_fdot2_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: f16, %arg3: bf16, %arg4: f32):
    %0 = "rocdl.fdot2"(%arg0, %arg0, %arg4) <{clamp = false}> : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %1 = "rocdl.fdot2"(%arg0, %arg0, %arg4) <{clamp = true}> : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %2 = "rocdl.fdot2.f32.bf16"(%arg1, %arg1, %arg4) <{clamp = false}> : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %3 = "rocdl.fdot2.f32.bf16"(%arg1, %arg1, %arg4) <{clamp = true}> : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %4 = "rocdl.fdot2.f16.f16"(%arg0, %arg0, %arg2) : (vector<2xf16>, vector<2xf16>, f16) -> f16
    %5 = "rocdl.fdot2.bf16.bf16"(%arg1, %arg1, %arg3) : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

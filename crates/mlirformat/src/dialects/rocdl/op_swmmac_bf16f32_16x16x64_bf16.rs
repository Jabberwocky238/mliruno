#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.swmmac.bf16f32.16x16x64.bf16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type($a $b $c $index, $res)",
    results(res),
    ods(
        "signA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "signB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "reuseA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "reuseB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Integer
    ]),
    types(
        "a" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "b" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "c" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ])
    )
)]
pub struct swmmac_bf16f32_16x16x64_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[attr(name = "signA", int = "i1", default = "0")]
    pub sign_a: Option<Attribute<'a>>,
    #[attr(name = "signB", int = "i1", default = "0")]
    pub sign_b: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept swmmac_bf16f32_16x16x64_bf16_upstream {
            input: r#"llvm.func @rocdl.swmmac(%v32f16 : vector<32xf16>, %v32bf16 : vector<32xbf16>,
                        %v16f16 : vector<16xf16>, %v16bf16 : vector<16xbf16>, %v16i32 : vector<16xi32>, %v16i16 : vector<16xi16>,
                        %v8f32 : vector<8xf32>, %v8i32 : vector<8xi32>, %v8f16 : vector<8xf16>, %v8bf16 : vector<8xbf16>, %v8i16 : vector<8xi16>,
                        %v2i32 : vector<2xi32>, %v1i32 : i32, %index : i32) -> vector<8xf32> {
  %w32_0 = rocdl.swmmac.f32.16x16x32.f16 %v8f16, %v16f16, %v8f32, %index : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>
  %w32_15 = rocdl.swmmac.bf16f32.16x16x64.bf16 %v16bf16, %v32bf16, %v8bf16, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
  llvm.return %w32_0 : vector<8xf32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.swmmac(%arg0: vector<32xf16>, %arg1: vector<32xbf16>, %arg2: vector<16xf16>, %arg3: vector<16xbf16>, %arg4: vector<16xi32>, %arg5: vector<16xi16>, %arg6: vector<8xf32>, %arg7: vector<8xi32>, %arg8: vector<8xf16>, %arg9: vector<8xbf16>, %arg10: vector<8xi16>, %arg11: vector<2xi32>, %arg12: i32, %arg13: i32) -> vector<8xf32> {
    %0 = rocdl.swmmac.f32.16x16x32.f16 %arg8, %arg2, %arg6, %arg13 : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %1 = rocdl.swmmac.bf16f32.16x16x64.bf16 %arg3, %arg1, %arg9, %arg13 : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<32xf16>, vector<32xbf16>, vector<16xf16>, vector<16xbf16>, vector<16xi32>, vector<16xi16>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi16>, vector<2xi32>, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.swmmac", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<32xf16>, %arg1: vector<32xbf16>, %arg2: vector<16xf16>, %arg3: vector<16xbf16>, %arg4: vector<16xi32>, %arg5: vector<16xi16>, %arg6: vector<8xf32>, %arg7: vector<8xi32>, %arg8: vector<8xf16>, %arg9: vector<8xbf16>, %arg10: vector<8xi16>, %arg11: vector<2xi32>, %arg12: i32, %arg13: i32):
    %0 = "rocdl.swmmac.f32.16x16x32.f16"(%arg8, %arg2, %arg6, %arg13) : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %1 = "rocdl.swmmac.bf16f32.16x16x64.bf16"(%arg3, %arg1, %arg9, %arg13) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

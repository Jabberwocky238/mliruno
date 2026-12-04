#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.swizzle_bitmode`: AMDGPU ds_swizzle op, bitmode variant
///
/// High-level wrapper on bitmode `rocdl.ds_swizzle` op, masks are represented
/// as separate fields so user won't need to do manual bitpacking.
///
/// Supports arbitrary int/float/vector types, which will be repacked to i32 and
/// one or more `rocdl.ds_swizzle` ops during lowering.
#[mlir::op(
    "amdgpu.swizzle_bitmode",
    format = "$src $and_mask $or_mask $xor_mask attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "and_mask" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "or_mask" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "xor_mask" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "src" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    ),
    matches("all of {result, src} have same type" = Same(
        What::Type,
        &[
            "result",
            "src"
        ]
    ))
)]
pub struct SwizzleBitModeOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[attr(int = "i32")]
    pub and_mask: Attribute<'a>,
    #[attr(int = "i32")]
    pub or_mask: Attribute<'a>,
    #[attr(int = "i32")]
    pub xor_mask: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept swizzle_bitmode_accept_0 {
            input: r#"func.func @test_swizzle_i32(%arg0 : i32) -> i32 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : i32
  return %0 : i32
}

func.func @test_swizzle_f32(%arg0 : f32) -> f32 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f32
  return %0 : f32
}

func.func @test_swizzle_f16(%arg0 : f16) -> f16 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f16
  return %0 : f16
}

func.func @test_swizzle_2xi32(%arg0 : vector<2xi32>) -> vector<2xi32> {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<2xi32>
  return %0 : vector<2xi32>
}

func.func @test_swizzle_4xf16(%arg0 : vector<4xf16>) -> vector<4xf16> {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<4xf16>
  return %0 : vector<4xf16>
}
"#,
            custom: r#"module {
  func.func @test_swizzle_i32(%arg0: i32) -> i32 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : i32
    return %0 : i32
  }
  func.func @test_swizzle_f32(%arg0: f32) -> f32 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f32
    return %0 : f32
  }
  func.func @test_swizzle_f16(%arg0: f16) -> f16 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f16
    return %0 : f16
  }
  func.func @test_swizzle_2xi32(%arg0: vector<2xi32>) -> vector<2xi32> {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @test_swizzle_4xf16(%arg0: vector<4xf16>) -> vector<4xf16> {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<4xf16>
    return %0 : vector<4xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "test_swizzle_i32"}> ({
  ^bb0(%arg4: i32):
    %4 = "amdgpu.swizzle_bitmode"(%arg4) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "test_swizzle_f32"}> ({
  ^bb0(%arg3: f32):
    %3 = "amdgpu.swizzle_bitmode"(%arg3) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16) -> f16, sym_name = "test_swizzle_f16"}> ({
  ^bb0(%arg2: f16):
    %2 = "amdgpu.swizzle_bitmode"(%arg2) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (f16) -> f16
    "func.return"(%2) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "test_swizzle_2xi32"}> ({
  ^bb0(%arg1: vector<2xi32>):
    %1 = "amdgpu.swizzle_bitmode"(%arg1) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (vector<2xi32>) -> vector<2xi32>
    "func.return"(%1) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf16>) -> vector<4xf16>, sym_name = "test_swizzle_4xf16"}> ({
  ^bb0(%arg0: vector<4xf16>):
    %0 = "amdgpu.swizzle_bitmode"(%arg0) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (vector<4xf16>) -> vector<4xf16>
    "func.return"(%0) : (vector<4xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

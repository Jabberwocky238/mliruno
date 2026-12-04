#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.packed_stoch_round_fp8`: Round float stochiastically into a packed vector of 8-bit floats
///
/// Round the input `source`, adding in `stochiasticParam`, and place it into
/// the `storeIndex`th element of `res`.
///
/// If `existing` is passed in, elements of `res` other than the one at `storeIndex`
/// are copied from `existing`.
///
/// The reason for this odd signature is that AMD GPUs cannot easily work with
/// sub-registers, and so the conversion intrinsics (which are currently the
/// only way to work with 8-bit float types) take packed vectors of 4 8-bit
/// values.
#[mlir::op(
    "amdgpu.packed_stoch_round_fp8",
    format = "attr-dict $source `+` $stochiasticParam `into` ($existing^):(`undef`)? `[` $storeIndex `]` `:` type($source) `to` type($res) (`into` type($existing)^)?",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types(
        "source" = Tp::Float(FloatKind::F32),
        "stochiasticParam" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "existing" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F8E4M3FNUZ),
                Tp::Float(FloatKind::F8E5M2FNUZ),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ])),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F8E4M3FNUZ),
                Tp::Float(FloatKind::F8E5M2FNUZ),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ])),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ])
    )
)]
pub struct PackedStochRoundFp8Op<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(stochiastic_param_ty, name = "stochiasticParam")]
    pub stochiastic_param: ValueId,
    #[slot(existing_ty)]
    pub existing: Vec<ValueId>,
    #[attr(name = "storeIndex", int = "i32")]
    pub store_index: Attribute<'a>,
    #[dtype(is = f32)]
    pub source_ty: Type<'a>,
    #[dtype(is = i32)]
    pub stochiastic_param_ty: Type<'a>,
    pub existing_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept packed_stoch_round_fp8_upstream {
            input: r#"func.func @packed_stoch_round(%v: f32, %s: i32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_stoch_round_fp8 %v + %s into undef[0] : f32 to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}
"#,
            custom: r#"module {
  func.func @packed_stoch_round(%arg0: f32, %arg1: i32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_stoch_round_fp8 %arg0 + %arg1 into undef[0] : f32 to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> vector<4xf8E4M3FN>, sym_name = "packed_stoch_round"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "amdgpu.packed_stoch_round_fp8"(%arg0, %arg1) <{storeIndex = 0 : i32}> : (f32, i32) -> vector<4xf8E4M3FN>
    "func.return"(%0) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept packed_stoch_round_fp8_cover_0 {
            input: r#"func.func @packed_stoch_round_into(%v: f32, %s: i32, %existing: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_stoch_round_fp8 %v + %s into %existing[1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}
"#,
            custom: r#"module {
  func.func @packed_stoch_round_into(%arg0: f32, %arg1: i32, %arg2: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_stoch_round_fp8 %arg0 + %arg1 into %arg2[1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32, vector<4xf8E5M2>) -> vector<4xf8E5M2>, sym_name = "packed_stoch_round_into"}> ({
  ^bb0(%arg0: f32, %arg1: i32, %arg2: vector<4xf8E5M2>):
    %0 = "amdgpu.packed_stoch_round_fp8"(%arg0, %arg1, %arg2) <{storeIndex = 1 : i32}> : (f32, i32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%0) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

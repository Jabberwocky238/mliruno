#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorInsertDynamic`: Make a copy of a vector, with a single, variably selected, component     modified.
///
/// Result Type must be an OpTypeVector.
///
/// Vector must have the same type as Result Type and is the vector that the
/// non-written components are copied from.
///
/// Component is the value supplied for the component selected by Index. It
/// must have the same type as the type of components in Result Type.
///
/// Index must be a scalar integer. It is interpreted as a 0-based index of
/// which component to modify.
///
/// Behavior is undefined if Index's value is less than zero or greater than
/// or equal to the number of components in Vector.
///
/// #### Example:
///
/// ```mlir
/// %scalar = ... : f32
/// %2 = spirv.VectorInsertDynamic %scalar, %0[%1] : vector<8xf32>, i32
/// ```
#[mlir::op(
    "spirv.VectorInsertDynamic",
    format = "$component `,` $vector `[` $index `]` attr-dict `:` type($vector) `,` type($index)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Any,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    3
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        "component" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )
        ]),
        "index" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    3
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ])
    ),
    matches(
        "type of 'component' matches element type of 'vector'" = With(
            "vector",
            "component",
            Xf::Elem
        ),
        "all of {vector, result} have same type" = Same(
            What::Type,
            &[
                "vector",
                "result"
            ]
        )
    )
)]
pub struct VectorInsertDynamicOp<'a> {
    #[slot(result)]
    pub vector: ValueId,
    #[slot(component_ty)]
    pub component: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[dtype(el = result)]
    pub component_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept vectorinsertdynamic_accept_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @composite_insert(%arg0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>, %arg1: !spirv.array<4xf32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)> "None" {
    %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4xf32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
    spirv.ReturnValue %0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
  }
  spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2 : f32) -> vector<3xf32> "None" {
    %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
  spirv.func @vector_dynamic_extract(%vec: vector<4xf32>, %id : i32) -> f32 "None" {
    %0 = spirv.VectorExtractDynamic %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: f32
  }
  spirv.func @vector_dynamic_insert(%val: f32, %vec: vector<4xf32>, %id : i32) -> vector<4xf32> "None" {
    %0 = spirv.VectorInsertDynamic %val, %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: vector<4xf32>
  }
  spirv.func @vector_shuffle(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> "None" {
    %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @composite_insert(%arg0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg1: !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)> "None" {
      %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4 x f32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      spirv.ReturnValue %0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
    }
    spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2: f32) -> vector<3xf32> "None" {
      %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
    spirv.func @vector_dynamic_extract(%arg0: vector<4xf32>, %arg1: i32) -> f32 "None" {
      %0 = spirv.VectorExtractDynamic %arg0[%arg1] : vector<4xf32>, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @vector_dynamic_insert(%arg0: f32, %arg1: vector<4xf32>, %arg2: i32) -> vector<4xf32> "None" {
      %0 = spirv.VectorInsertDynamic %arg0, %arg1[%arg2] : vector<4xf32>, i32
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @vector_shuffle(%arg0: vector<4xf32>, %arg1: vector<2xf32>) -> vector<3xf32> "None" {
      %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, sym_name = "composite_insert"}> ({
    ^bb0(%arg10: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg11: !spirv.array<4 x f32>):
      %4 = "spirv.CompositeInsert"(%arg11, %arg10) <{indices = [1 : i32, 0 : i32]}> : (!spirv.array<4 x f32>, !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      "spirv.ReturnValue"(%4) : (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> vector<3xf32>, sym_name = "composite_construct_vector"}> ({
    ^bb0(%arg7: f32, %arg8: f32, %arg9: f32):
      %3 = "spirv.CompositeConstruct"(%arg7, %arg8, %arg9) : (f32, f32, f32) -> vector<3xf32>
      "spirv.ReturnValue"(%3) : (vector<3xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, i32) -> f32, sym_name = "vector_dynamic_extract"}> ({
    ^bb0(%arg5: vector<4xf32>, %arg6: i32):
      %2 = "spirv.VectorExtractDynamic"(%arg5, %arg6) : (vector<4xf32>, i32) -> f32
      "spirv.ReturnValue"(%2) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<4xf32>, i32) -> vector<4xf32>, sym_name = "vector_dynamic_insert"}> ({
    ^bb0(%arg2: f32, %arg3: vector<4xf32>, %arg4: i32):
      %1 = "spirv.VectorInsertDynamic"(%arg3, %arg2, %arg4) : (vector<4xf32>, f32, i32) -> vector<4xf32>
      "spirv.ReturnValue"(%1) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle"}> ({
    ^bb0(%arg0: vector<4xf32>, %arg1: vector<2xf32>):
      %0 = "spirv.VectorShuffle"(%arg0, %arg1) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf32>, vector<2xf32>) -> vector<3xf32>
      "spirv.ReturnValue"(%0) : (vector<3xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use super::_verify::bare;
use crate::ShapedKind;
use alloc::string::ToString;
use crate::Type;

/// `spirv.CompositeConstruct`: Construct a new composite object from a set of constituent objects.
///
/// Result Type must be a composite type, whose top-level
/// members/elements/components/columns have the same type as the types of
/// the operands, with one exception. The exception is that for constructing
/// a vector, the operands may also be vectors with the same component type
/// as the Result Type component type. When constructing a vector, the total
/// number of components in all the operands must equal the number of
/// components in Result Type.
///
/// Constituents will become members of a structure, or elements of an
/// array, or components of a vector, or columns of a matrix. There must be
/// exactly one Constituent for each top-level
/// member/element/component/column of the result, with one exception. The
/// exception is that for constructing a vector, a contiguous subset of the
/// scalars consumed can be represented by a vector operand instead. The
/// Constituents must appear in the order needed by the definition of the
/// type of the result. When constructing a vector, there must be at least
/// two Constituent operands.
///
/// #### Example:
///
/// ```mlir
/// %a = spirv.CompositeConstruct %1, %2, %3 : vector<3xf32>
/// %b = spirv.CompositeConstruct %a, %1 : (vector<3xf32>, f32) -> vector<4xf32>
///
/// %c = spirv.CompositeConstruct %1 :
///   (f32) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
///
/// %d = spirv.CompositeConstruct %a, %4, %5 :
///   (vector<3xf32>, !spirv.array<4xf32>, !spirv.struct<(f32)>) ->
///     !spirv.struct<(vector<3xf32>, !spirv.array<4xf32>, !spirv.struct<(f32)>)>
/// ```
#[mlir::op(
    "spirv.CompositeConstruct",
    format = "$constituents attr-dict `:` `(` qualified(type($constituents)) `)` `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "constituents" = Tp::Or(&[
            Tp::NoneType,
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
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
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
                    Tp::Float(FloatKind::F64)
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
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
            Tp::And(&[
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
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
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
                    Tp::Float(FloatKind::F64)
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
            Tp::And(&[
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
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.arm.tensor")
        ])
    ),
    verifier
)]
pub struct CompositeConstructOp<'a> {
    #[slot(constituents_ty)]
    pub constituents: Vec<ValueId>,
    pub constituents_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for CompositeConstructOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, outs) = (&__inputs, &__outputs);
            let Some(r) = outs.first() else { return Ok(()) };
            let rt = r.to_string();
            let Some((n, elems)) = Rules::composite(&rt) else { return Ok(()) };
            if rt.trim_start().starts_with("!spirv.coopmatrix<") {
                if ins.len() != 1 {
                    return Err(alloc::format!("has incorrect number of operands: expected 1, but provided {}", ins.len()));
                }
                if bare(&elems[0]) != bare(&ins[0].to_string()) {
                    return Err(alloc::format!("operand type mismatch: expected operand type '{}', but provided '{}'", elems[0], ins[0]));
                }
                return Ok(());
            }
            let Some(n) = n else { return Ok(()) };
            if ins.len() == n {
                for (i, t) in ins.iter().enumerate() {
                    if let Some(e) = Rules::member(&elems, i)
                        && bare(e) != bare(&t.to_string())
                    {
                        return Err(alloc::format!("operand type mismatch: expected operand type '{e}', but provided '{t}'"));
                    }
                }
                return Ok(());
            }
            if !matches!(r, Type::Shaped(s) if s.kind == ShapedKind::Vector) {
                return Err("expected to return a vector or cooperative matrix when the number of constituents is less than what the result needs".into());
            }
            let mut total = 0;
            for t in ins {
                let (k, e) = match t {
                    Type::Shaped(s) if s.kind == ShapedKind::Vector => (Rules::lanes(t).unwrap_or(0), t.element_type()),
                    Type::Integer { .. } | Type::Float(_) => (1, t),
                    _ => return Err(alloc::format!("operand type mismatch: expected operand to have a scalar or vector type, but provided '{t}'")),
                };
                if !Rules::same(e, r.element_type()) {
                    return Err(alloc::format!("operand element type mismatch: expected to be '{}', but provided '{e}'", r.element_type()));
                }
                total += k;
            }
            if total != n {
                return Err(alloc::format!("has incorrect number of operands: expected {n}, but provided {total}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept compositeconstruct_accept_0 {
            input: r#"func.func @extract_construct(%val1: vector<3xf32>, %val2: f32) -> (f32, f32) {
  %construct = spirv.CompositeConstruct %val1, %val2 : (vector<3xf32>, f32) -> vector<4xf32>
  %1 = spirv.CompositeExtract %construct[0 : i32] : vector<4xf32>
  %2 = spirv.CompositeExtract %construct[1 : i32] : vector<4xf32>
  return %1, %2 : f32, f32
}
"#,
            custom: r#"module {
  func.func @extract_construct(%arg0: vector<3xf32>, %arg1: f32) -> (f32, f32) {
    %0 = spirv.CompositeConstruct %arg0, %arg1 : (vector<3xf32>, f32) -> vector<4xf32>
    %1 = spirv.CompositeExtract %0[0 : i32] : vector<4xf32>
    %2 = spirv.CompositeExtract %0[1 : i32] : vector<4xf32>
    return %1, %2 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, f32) -> (f32, f32), sym_name = "extract_construct"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: f32):
    %0 = "spirv.CompositeConstruct"(%arg0, %arg1) : (vector<3xf32>, f32) -> vector<4xf32>
    %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (vector<4xf32>) -> f32
    %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (vector<4xf32>) -> f32
    "func.return"(%1, %2) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compositeconstruct_accept_1 {
            input: r#"func.func @extract_construct(%val1: vector<2xf32>, %val2: vector<2xf32>) -> (vector<2xf32>, vector<2xf32>) {
  %construct = spirv.CompositeConstruct %val1, %val2 : (vector<2xf32>, vector<2xf32>) -> !spirv.array<2xvector<2xf32>>
  %1 = spirv.CompositeExtract %construct[0 : i32] : !spirv.array<2xvector<2xf32>>
  %2 = spirv.CompositeExtract %construct[1 : i32] : !spirv.array<2xvector<2xf32>>
  return %1, %2 : vector<2xf32>, vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @extract_construct(%arg0: vector<2xf32>, %arg1: vector<2xf32>) -> (vector<2xf32>, vector<2xf32>) {
    %0 = spirv.CompositeConstruct %arg0, %arg1 : (vector<2xf32>, vector<2xf32>) -> !spirv.array<2 x vector<2xf32>>
    %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.array<2 x vector<2xf32>>
    %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.array<2 x vector<2xf32>>
    return %1, %2 : vector<2xf32>, vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<2xf32>) -> (vector<2xf32>, vector<2xf32>), sym_name = "extract_construct"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<2xf32>):
    %0 = "spirv.CompositeConstruct"(%arg0, %arg1) : (vector<2xf32>, vector<2xf32>) -> !spirv.array<2 x vector<2xf32>>
    %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (!spirv.array<2 x vector<2xf32>>) -> vector<2xf32>
    %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (!spirv.array<2 x vector<2xf32>>) -> vector<2xf32>
    "func.return"(%1, %2) : (vector<2xf32>, vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compositeconstruct_accept_2 {
            input: r#"  func.func @fold_composite_op(%val1: f32, %val2: f32, %val3: f32) -> f32 {
    %composite = spirv.CompositeConstruct %val1, %val1, %val1 : (f32, f32, f32) -> !spirv.struct<(f32, f32, f32)>
    %insert = spirv.CompositeInsert %val2, %composite[1 : i32] : f32 into !spirv.struct<(f32, f32, f32)>
    %1 = spirv.CompositeInsert %val3, %insert[2 : i32] : f32 into !spirv.struct<(f32, f32, f32)>
    %2 = spirv.CompositeExtract %1[0 : i32] : !spirv.struct<(f32, f32, f32)>
    return %2 : f32
  }
"#,
            custom: r#"module {
  func.func @fold_composite_op(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = spirv.CompositeConstruct %arg0, %arg0, %arg0 : (f32, f32, f32) -> !spirv.struct<(f32, f32, f32)>
    %1 = spirv.CompositeInsert %arg1, %0[1 : i32] : f32 into !spirv.struct<(f32, f32, f32)>
    %2 = spirv.CompositeInsert %arg2, %1[2 : i32] : f32 into !spirv.struct<(f32, f32, f32)>
    %3 = spirv.CompositeExtract %2[0 : i32] : !spirv.struct<(f32, f32, f32)>
    return %3 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> f32, sym_name = "fold_composite_op"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "spirv.CompositeConstruct"(%arg0, %arg0, %arg0) : (f32, f32, f32) -> !spirv.struct<(f32, f32, f32)>
    %1 = "spirv.CompositeInsert"(%arg1, %0) <{indices = [1 : i32]}> : (f32, !spirv.struct<(f32, f32, f32)>) -> !spirv.struct<(f32, f32, f32)>
    %2 = "spirv.CompositeInsert"(%arg2, %1) <{indices = [2 : i32]}> : (f32, !spirv.struct<(f32, f32, f32)>) -> !spirv.struct<(f32, f32, f32)>
    %3 = "spirv.CompositeExtract"(%2) <{indices = [0 : i32]}> : (!spirv.struct<(f32, f32, f32)>) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify compositeconstruct_reject_verify_3 {
            input: r#"func.func @composite_construct_array(%arg0: f32) -> !spirv.array<4xf32> {
  %0 = spirv.CompositeConstruct %arg0 : (f32) -> !spirv.array<4xf32>
  return %0: !spirv.array<4xf32>
}
"#,
            error: r#"'spirv.CompositeConstruct' op expected to return a vector or cooperative matrix when the number of constituents is less than what the result needs"#,
        }
        reject_verify compositeconstruct_reject_verify_4 {
            input: r#"func.func @composite_construct_invalid_result_type(%arg0: f32, %arg1: f32, %arg2 : f32) -> vector<3xf32> {
  %0 = spirv.CompositeConstruct %arg0, %arg2 : (f32, f32) -> vector<3xf32>
  return %0: vector<3xf32>
}
"#,
            error: r#"'spirv.CompositeConstruct' op has incorrect number of operands: expected 3, but provided 2"#,
        }
        reject_verify compositeconstruct_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, f32) -> (f32, f32), sym_name = "extract_construct"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: f32):
    %0 = "spirv.CompositeConstruct"() : () -> vector<4xf32>
    %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (vector<4xf32>) -> f32
    %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (vector<4xf32>) -> f32
    "func.return"(%1, %2) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.CompositeConstruct' op has incorrect number of operands: expected 4, but provided 0"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for CompositeConstructOp<'a> {}

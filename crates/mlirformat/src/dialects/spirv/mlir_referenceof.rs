#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::attr_type;
use super::_verify::bare;
use crate::Attribute;
use alloc::string::ToString;
use crate::Type;

/// `spirv.mlir.referenceof`: Reference a specialization constant.
///
/// Specialization constants in module scope are defined using symbol names.
/// This op generates an SSA value that can be used to refer to the symbol
/// within function scope for use in ops that expect an SSA value.
/// This operation has no corresponding SPIR-V instruction; it's merely used
/// for modelling purpose in the SPIR-V dialect. This op's return type is
/// the same as the specialization constant.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.mlir.referenceof @spec_const : f32
/// ```
///
/// TODO Add support for composite specialization constants.
#[mlir::op(
    "spirv.mlir.referenceof",
    format = "$spec_const attr-dict `:` type($reference)",
    results(reference),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("spec_const" = C::FlatSymbolRef),
    types("reference" = Tp::Or(&[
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
    ])),
    verifier
)]
pub struct ReferenceOfOp<'a> {
    pub spec_const: Attribute<'a>,
    pub reference: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ReferenceOfOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                let __spec_const = crate::Op::prop(self, "spec_const");

                let Some(Attribute::SymbolRef(r)) = __spec_const.as_ref() else { return Ok(()) };
                let name = r.last().map_or("", |n| n.trim_matches('"'));
                let found = v.nearest_symbol(name);
                let ty = match found {
                    Some(c) if v.ssa().name(c) == "spirv.SpecConstant" => v.ssa().op(c).prop("default_value").and_then(|a| attr_type(&a)),
                    Some(c) if v.ssa().name(c) == "spirv.SpecConstantComposite" => match v.ssa().op(c).prop("type") {
                        Some(Attribute::Type(t)) => Some(t.to_string()),
                        _ => None,
                    },
                    _ => return Err("expected spirv.SpecConstant or spirv.SpecConstantComposite symbol".into()),
                };
                if let (Some(t), Some(r)) = (ty, outs.first())
                    && bare(&t) != bare(&r.to_string())
                {
                    return Err("result type mismatch with the referenced specialization constant's type".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_referenceof_accept_0 {
            input: r#"spirv.SpecConstant @sc = 5 : i32
func.func @reference_of() {
  %0 = spirv.mlir.referenceof @sc : i32
  return
}
"#,
            custom: r#"module {
  spirv.SpecConstant @sc = 5 : i32
  func.func @reference_of() {
    %0 = spirv.mlir.referenceof @sc : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.SpecConstant"() <{default_value = 5 : i32, sym_name = "sc"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "reference_of"}> ({
    %0 = "spirv.mlir.referenceof"() <{spec_const = @sc}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_referenceof_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 42 : i32
  spirv.func @variable_init_spec_constant() -> () "None" {
    %0 = spirv.mlir.referenceof @sc : i32
    %1 = spirv.Variable init(%0) : !spirv.ptr<i32, Function>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc = 42 : i32
    spirv.func @variable_init_spec_constant() "None" {
      %0 = spirv.mlir.referenceof @sc : i32
      %1 = spirv.Variable init(%0) : !spirv.ptr<i32, Function>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 42 : i32, sym_name = "sc"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "variable_init_spec_constant"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc}> : () -> i32
      %1 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_referenceof_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 42 : i32

  spirv.func @foo() -> i32 "None" {
    %0 = spirv.mlir.referenceof @sc : i32
    %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %0) : (i32, i32) -> i32
    spirv.ReturnValue %1 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc = 42 : i32
    spirv.func @foo() -> i32 "None" {
      %0 = spirv.mlir.referenceof @sc : i32
      %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %0) : (i32, i32) -> i32
      spirv.ReturnValue %1 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 42 : i32, sym_name = "sc"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "foo"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc}> : () -> i32
      %1 = "spirv.SpecConstantOperation"() ({
        %2 = "spirv.ISub"(%0, %0) : (i32, i32) -> i32
        "spirv.mlir.yield"(%2) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_referenceof_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo() -> () "None" {
    %0 = spirv.mlir.referenceof @sc : i32
    spirv.Return
  }
}
"#,
            error: r#"'spirv.mlir.referenceof' op expected spirv.SpecConstant or spirv.SpecConstantComposite symbol"#,
        }
        reject_verify mlir_referenceof_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 42 : i32
  spirv.func @foo() -> () "None" {
    %0 = spirv.mlir.referenceof @sc : f32
    spirv.Return
  }
}
"#,
            error: r#"'spirv.mlir.referenceof' op result type mismatch with the referenced specialization constant's type"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ReferenceOfOp<'a> {}

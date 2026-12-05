#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::{format, string::String, vec};
use crate::{AsmNamed, asm_int};
use crate::Attribute;
use alloc::string::ToString;

/// `spirv.Constant 1 : i32`, `spirv.Constant [..] : !spirv.array<..>`: the value, then the type
/// where the value has none of its own or is an array or a struct
#[mlir::op(
    "spirv.Constant",
    custom,
    asm_names = names,
    results(constant),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    types("constant" = Tp::Or(&[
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
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub constant: crate::Type<'a>,
}

impl ConstantOp<'_> {
    pub(super) fn aggregate(t: &crate::Type<'_>) -> bool {
        matches!(t, crate::Type::Extended(e) if e.name == "spirv.array" || e.name == "spirv.struct")
    }
}

/// A typed number or dense elements as MLIR prints them (`0.5 : f32` as `5.000000e-01 : f32`,
/// `255 : i8` as `-1 : i8`, `dense<0.> : vector<2xf32>` as `dense<0.000000e+00> : ..`);
/// any other attribute as it is
pub(super) fn typed_number<'a>(a: &Attribute<'a>) -> Attribute<'a> {
    match a {
        Attribute::Int { ty: Some(_), .. } | Attribute::Float { ty: Some(_), .. } => crate::Const::try_from(a).map_or_else(|()| a.clone(), Attribute::from),
        Attribute::Builtin { name, body, ty: Some(t) } if name == "dense" => {
            // a !spirv.arm.tensor's elements read as the builtin tensor of its shape
            let as_tensor = match SpirvType::try_from(t) {
                Ok(SpirvType::TensorArm { shape: Some(shape), elem }) => Some(crate::Type::tensor(&shape, (*elem).clone())),
                _ => None,
            };
            let read = Attribute::Builtin { name: name.clone(), body: body.clone(), ty: Some(as_tensor.clone().unwrap_or_else(|| t.clone())) };
            match (crate::Const::try_from(&read).map(Attribute::from), as_tensor) {
                (Ok(Attribute::Builtin { name, body, .. }), Some(_)) => Attribute::Builtin { name, body, ty: Some(t.clone()) },
                (Ok(printed), None) => printed,
                _ => a.clone(),
            }
        }
        Attribute::Array(xs) => Attribute::Array(xs.iter().map(typed_number).collect()),
        _ => a.clone(),
    }
}

impl<'a> crate::Print<'a> for ConstantOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ConstantOp::parts(p.ssa(), op);
        // the custom form has no attributes; nor a type the value does not tell, but where the
        // type is an array or a struct
        let shown = attr_type(&self.value);
        if !p.attributes(op).is_empty() || (!Self::aggregate(&parts.constant) && shown.as_ref() != Some(&parts.constant)) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {}", typed_number(&self.value))?;
        if Self::aggregate(&parts.constant) {
            write!(p, " : {}", parts.constant)?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for ConstantOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let value = p.attr()?;
        let mut ty = attr_type(&value);
        let tensor = |t: &Option<crate::Type<'_>>| matches!(t, Some(crate::Type::Shaped(s)) if s.kind == crate::ShapedKind::Tensor);
        if ty.is_none() || tensor(&ty) {
            p.expect(":")?;
            ty = Some(p.ty()?);
        } else if matches!(&ty, Some(crate::Type::Extended(e)) if e.name == "spirv.arm.tensor") && p.eat(":") {
            ty = Some(p.ty()?);
        }
        let Some(constant) = ty else { return p.err("expected a type") };
        let (__value, __constant, __attrs, __loc,) = (value, constant, Vec::new(), p.opt_loc()?,);
        let op = ConstantOp { value: __value, ..Default::default() };
        let state = ConstantOp::state(ConstantOpParts { constant: __constant }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

/// MLIR's `spirv::ConstantOp::getAsmResultNames`: `%true` / `%false` for an i1, else `%cst`, an
/// integer's value, `_<type>` for an integer or a float, `_vec_<n>x<element>` for a vector
fn names<'a, O: crate::Registry<'a>>(op: &ConstantOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    let ty = ssa.results(id).first().map(|v| ssa.value_type(*v));
    let mut name = String::from("cst");
    if let (Some(a @ (crate::Attribute::Int { .. } | crate::Attribute::Bool(_))), Some(crate::Type::Integer { signedness, width })) = (crate::Op::prop(op, "value").as_ref(), ty) {
        let v = match a {
            crate::Attribute::Bool(b) => i128::from(*b),
            _ => asm_int(a, *width).and_then(|s| s.parse::<i128>().ok()).unwrap_or_default(),
        };
        if *width == 1 {
            return vec![Some(String::from(if v != 0 { "true" } else { "false" }))];
        }
        if *signedness == crate::Signedness::Unsigned && v < 0 {
            name += &format!("{}", (v as u128) & (u128::MAX >> (128 - width.min(&128))));
        } else {
            name += &format!("{v}");
        }
    }
    match ty {
        Some(t @ (crate::Type::Integer { .. } | crate::Type::Float(_))) => name += &format!("_{t}"),
        Some(crate::Type::Shaped(s)) if s.kind == crate::ShapedKind::Vector => {
            let n = match s.shape.as_deref() {
                Some([crate::Dim::Static(n) | crate::Dim::Scalable(n), ..]) => *n,
                _ => -1,
            };
            name += &format!("_vec_{n}");
            if matches!(*s.elem, crate::Type::Integer { .. } | crate::Type::Float(_)) {
                name += &format!("x{}", s.elem);
            }
        }
        _ => {}
    }
    vec![Some(name)]
}

impl<'a> crate::VerifyOp<'a> for ConstantOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let (ins, outs) = (&__inputs, &__outputs);
            match crate::Op::prop(self, "value").as_ref() {
                Some(Attribute::Unit) => return Err("cannot have attribute: unit".into()),
                Some(Attribute::Array(_)) => {
                    if let Some(r) = outs.first()
                        && let Some(b) = r.to_string().trim().strip_prefix("!spirv.struct<")
                        && !b.trim_start().starts_with('(')
                    {
                        return Err("cannot have an identified struct as a constant type".into());
                    }
                }
                _ => {}
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
            input: r#"func.func @main() {
  %2 = spirv.Constant -5 : si32
  %3 = vector.from_elements %2 : vector<1xsi32>
  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %cst-5_si32 = spirv.Constant -5 : si32
    %0 = vector.from_elements %cst-5_si32 : vector<1xsi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "spirv.Constant"() <{value = -5 : si32}> : () -> si32
    %1 = "vector.from_elements"(%0) : (si32) -> vector<1xsi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_1 {
            input: r#"func.func @deduplicate_scalar_constant() -> (i32, i32) {
  %0 = spirv.Constant 42 : i32
  %1 = spirv.Constant 42 : i32
  return %0, %1 : i32, i32
}
"#,
            custom: r#"module {
  func.func @deduplicate_scalar_constant() -> (i32, i32) {
    %cst42_i32 = spirv.Constant 42 : i32
    %cst42_i32_0 = spirv.Constant 42 : i32
    return %cst42_i32, %cst42_i32_0 : i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32), sym_name = "deduplicate_scalar_constant"}> ({
    %0 = "spirv.Constant"() <{value = 42 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 42 : i32}> : () -> i32
    "func.return"(%0, %1) : (i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_2 {
            input: r#"func.func @cond_branch() -> () {
  %true = spirv.Constant true
  spirv.BranchConditional %true, ^one, ^two
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @cond_branch() {
    %true = spirv.Constant true
    spirv.BranchConditional %true, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    spirv.Return
  ^bb2:  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "cond_branch"}> ({
    %0 = "spirv.Constant"() <{value = true}> : () -> i1
    "spirv.BranchConditional"(%0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify constant_reject_verify_3 {
            input: r#"func.func @unaccepted_std_attr() -> () {
  %0 = spirv.Constant unit : none
  return
}
"#,
            error: r#"'spirv.Constant' op cannot have attribute: unit"#,
        }
        reject_verify constant_reject_verify_4 {
            input: r#"func.func @struct_constant_identified() -> () {
  %0 = spirv.Constant [1 : i32] : !spirv.struct<S, (i32)>
  return
}
"#,
            error: r#"'spirv.Constant' op cannot have an identified struct as a constant type"#,
        }
    }
}

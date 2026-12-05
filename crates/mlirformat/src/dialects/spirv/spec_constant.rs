#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.SpecConstant @sym spec_id(1) = 42 : i32`
#[mlir::op(
    "spirv.SpecConstant",
    verifier,
    custom,
    ods("sym_name" = C::Str)
)]
pub struct SpecConstantOp<'a> {
    pub sym_name: Attribute<'a>,
    pub default_value: Attribute<'a>,
}

impl<'a> crate::Print<'a> for SpecConstantOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = SpecConstantOp::parts(p.ssa(), op);
        let attrs = p.attributes(op);
        let spec_id = attrs.iter().find(|a| a.name == "spec_id").and_then(|a| a.value.as_ref());
        let others = attrs.iter().any(|a| a.name != "spec_id");
        let (Some(name), false) = (symbol_text(&self.sym_name), others) else { return p.generic(op) };
        if spec_id.is_some_and(|s| !matches!(s, Attribute::Int { .. })) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        if let Some(Attribute::Int { lit, .. }) = spec_id {
            write!(p, " spec_id({lit})")?;
        }
        write!(p, " = {}", super::typed_number(&self.default_value))?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for SpecConstantOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut attrs = Vec::new();
        if p.eat_kw("spec_id") {
            p.expect("(")?;
            // (an integer written untyped: an i64, as MLIR reads it)
            let id = match p.attr()? {
                Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(crate::Type::int(64)) },
                a => a,
            };
            p.expect(")")?;
            attrs.push(crate::NamedAttr { name: "spec_id".into(), value: Some(id) });
        }
        p.expect("=")?;
        let default_value = p.attr()?;
        let (__sym_name, __default_value, __attrs, __loc,) = (sym_name, default_value, attrs, p.opt_loc()?,);
        let op = SpecConstantOp { sym_name: __sym_name, default_value: __default_value, ..Default::default() };
        let state = SpecConstantOp::state(SpecConstantOpParts { __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for SpecConstantOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::in_module(v)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept specconstant_accept_0 {
            input: r#"spirv.SpecConstant @sc = 4.0 : f32
spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
"#,
            custom: r#"module {
  spirv.SpecConstant @sc = 4.000000e+00 : f32
  spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.SpecConstant"() <{default_value = 4.000000e+00 : f32, sym_name = "sc"}> : () -> ()
  "spirv.GlobalVariable"() <{initializer = @sc, sym_name = "var", type = !spirv.ptr<f32, Private>}> : () -> ()
}) : () -> ()

"#,
        }
        accept specconstant_accept_1 {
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
        accept specconstant_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 4.0 : f32
  spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc = 4.000000e+00 : f32
    spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 4.000000e+00 : f32, sym_name = "sc"}> : () -> ()
    "spirv.GlobalVariable"() <{initializer = @sc, sym_name = "var", type = !spirv.ptr<f32, Private>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify specconstant_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 15 : i4
}
"#,
            error: r#"'spirv.SpecConstant' op default value bitwidth disallowed"#,
        }
        reject_verify specconstant_reject_verify_4 {
            input: r#"func.func @use_in_function() -> () {
  spirv.SpecConstant @sc = false
  return
}
"#,
            error: r#"'spirv.SpecConstant' op failed to verify that op must appear in a module-like op's block"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for SpecConstantOp<'a> {}

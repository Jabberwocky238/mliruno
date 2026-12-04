#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.SpecConstantComposite @sym (@a, @b) : !spirv.array<2 x i32>`
#[mlir::op(
    "spirv.SpecConstantComposite",
    custom,
    ods(
        "type" = C::Type(None),
        "sym_name" = C::Str
    )
)]
pub struct SpecConstantCompositeOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituents: Attribute<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for SpecConstantCompositeOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty), Attribute::Array(parts)) = (symbol_text(&self.sym_name), &self.type_, &self.constituents) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || parts.is_empty() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", crate::Sep(parts, ", "))?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for SpecConstantCompositeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for SpecConstantCompositeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        let parts = p.list(")", Parser::attr)?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let (__type_, __sym_name, __constituents, __attrs, __loc,) = (type_, sym_name, Attribute::Array(parts), Vec::new(), p.opt_loc()?,);
        let op = SpecConstantCompositeOp { type_: __type_, sym_name: __sym_name, constituents: __constituents, ..Default::default() };
        let state = SpecConstantCompositeOp::state(p, SpecConstantCompositeOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept specconstantcomposite_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc1 = 1.5 : f32
  spirv.SpecConstant @sc2 = 2.5 : f32
  spirv.SpecConstant @sc3 = 3.5 : f32
  spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : vector<3 x f32>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc1 = 1.500000e+00 : f32
    spirv.SpecConstant @sc2 = 2.500000e+00 : f32
    spirv.SpecConstant @sc3 = 3.500000e+00 : f32
    spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 1.500000e+00 : f32, sym_name = "sc1"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 2.500000e+00 : f32, sym_name = "sc2"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 3.500000e+00 : f32, sym_name = "sc3"}> : () -> ()
    "spirv.SpecConstantComposite"() <{constituents = [@sc1, @sc2, @sc3], sym_name = "scc", type = vector<3xf32>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept specconstantcomposite_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc1 = 1.5 : f32
  spirv.SpecConstant @sc2 = 2.5 : f32
  spirv.SpecConstant @sc3 = 3.5 : f32
  spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.array<3 x f32>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc1 = 1.500000e+00 : f32
    spirv.SpecConstant @sc2 = 2.500000e+00 : f32
    spirv.SpecConstant @sc3 = 3.500000e+00 : f32
    spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.array<3 x f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 1.500000e+00 : f32, sym_name = "sc1"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 2.500000e+00 : f32, sym_name = "sc2"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 3.500000e+00 : f32, sym_name = "sc3"}> : () -> ()
    "spirv.SpecConstantComposite"() <{constituents = [@sc1, @sc2, @sc3], sym_name = "scc", type = !spirv.array<3 x f32>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept specconstantcomposite_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc1 = 1   : i32
  spirv.SpecConstant @sc2 = 2.5 : f32
  spirv.SpecConstant @sc3 = 3.5 : f32
  spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.struct<(i32, f32, f32)>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc1 = 1 : i32
    spirv.SpecConstant @sc2 = 2.500000e+00 : f32
    spirv.SpecConstant @sc3 = 3.500000e+00 : f32
    spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.struct<(i32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc1"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 2.500000e+00 : f32, sym_name = "sc2"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 3.500000e+00 : f32, sym_name = "sc3"}> : () -> ()
    "spirv.SpecConstantComposite"() <{constituents = [@sc1, @sc2, @sc3], sym_name = "scc", type = !spirv.struct<(i32, f32, f32)>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

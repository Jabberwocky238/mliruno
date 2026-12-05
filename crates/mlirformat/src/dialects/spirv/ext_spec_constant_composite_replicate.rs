#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.EXT.SpecConstantCompositeReplicate @sym (@a) : !spirv.array<2 x i32>`
#[mlir::op(
    "spirv.EXT.SpecConstantCompositeReplicate",
    verifier,
    custom,
    ods(
        "type" = C::Type(None),
        "sym_name" = C::Str,
        "constituent" = C::SymbolRef
    )
)]
pub struct EXTSpecConstantCompositeReplicateOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituent: Attribute<'a>,
}

impl<'a> crate::Print<'a> for EXTSpecConstantCompositeReplicateOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = EXTSpecConstantCompositeReplicateOp::parts(p.ssa(), op);
        let (Some(name), Attribute::Type(ty), true) = (symbol_text(&self.sym_name), &self.type_, p.attributes(op).is_empty()) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", self.constituent)?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for EXTSpecConstantCompositeReplicateOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        p.ws();
        if !p.at(b'@') {
            return p.err("expected a symbol reference");
        }
        let constituent = p.attr()?;
        p.expect(")")?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let (__type_, __sym_name, __constituent, __attrs, __loc,) = (type_, sym_name, constituent, Vec::new(), p.opt_loc()?,);
        let op = EXTSpecConstantCompositeReplicateOp { type_: __type_, sym_name: __sym_name, constituent: __constituent, ..Default::default() };
        let state = EXTSpecConstantCompositeReplicateOp::state(EXTSpecConstantCompositeReplicateOpParts { __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for EXTSpecConstantCompositeReplicateOp<'a> {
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
        accept ext_specconstantcompositereplicate_accept_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]> {

  spirv.SpecConstant @sc_i32_1 = 1 : i32

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_i32 (@sc_i32_1) : !spirv.array<3 x i32>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_i32 (@sc_i32_1) : !spirv.struct<(i32, i32, i32)>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_i32 (@sc_i32_1) : vector<3 x i32>

  spirv.SpecConstant @sc_f32_1 = 1.0 : f32

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_f32 (@sc_f32_1) : !spirv.array<3 x f32>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_f32 (@sc_f32_1) : !spirv.struct<(f32, f32, f32)>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_f32 (@sc_f32_1) : vector<3 x f32>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]> {
    spirv.SpecConstant @sc_i32_1 = 1 : i32
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_i32 (@sc_i32_1) : !spirv.array<3 x i32>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_i32 (@sc_i32_1) : !spirv.struct<(i32, i32, i32)>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_i32 (@sc_i32_1) : vector<3xi32>
    spirv.SpecConstant @sc_f32_1 = 1.000000e+00 : f32
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_f32 (@sc_f32_1) : !spirv.array<3 x f32>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_f32 (@sc_f32_1) : !spirv.struct<(f32, f32, f32)>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_f32 (@sc_f32_1) : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_array_of_i32", type = !spirv.array<3 x i32>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_struct_of_i32", type = !spirv.struct<(i32, i32, i32)>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_vector_of_i32", type = vector<3xi32>}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 1.000000e+00 : f32, sym_name = "sc_f32_1"}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_array_of_f32", type = !spirv.array<3 x f32>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_struct_of_f32", type = !spirv.struct<(f32, f32, f32)>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_vector_of_f32", type = vector<3xf32>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for EXTSpecConstantCompositeReplicateOp<'a> {}

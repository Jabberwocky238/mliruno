#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.ARM.GraphEntryPoint @graph, @var1, @var2`
#[mlir::op(
    "spirv.ARM.GraphEntryPoint",
    verifier,
    custom,
    ods("fn" = C::FlatSymbolRef)
)]
pub struct GraphEntryPointARMOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl<'a> crate::Print<'a> for GraphEntryPointARMOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = GraphEntryPointARMOp::parts(p.ssa(), op);
        let (Attribute::Array(vars), true) = (&self.interface, p.attributes(op).is_empty()) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {}", self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::Sep(vars, ", "))?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for GraphEntryPointARMOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let (__fn_, __interface, __attrs, __loc,) = (fn_, Attribute::Array(vars), Vec::new(), p.opt_loc()?,);
        let op = GraphEntryPointARMOp { fn_: __fn_, interface: __interface, ..Default::default() };
        let state = GraphEntryPointARMOp::state(GraphEntryPointARMOpParts { __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for GraphEntryPointARMOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::in_module(v)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_graphentrypoint_upstream {
            input: r#"spirv.ARM.GraphEntryPoint @entrypoint, @entrypoint_arg_0, @entrypoint_res_0
"#,
            custom: r#"module {
  spirv.ARM.GraphEntryPoint @entrypoint, @entrypoint_arg_0, @entrypoint_res_0
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.GraphEntryPoint"() <{fn = @entrypoint, interface = [@entrypoint_arg_0, @entrypoint_res_0]}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

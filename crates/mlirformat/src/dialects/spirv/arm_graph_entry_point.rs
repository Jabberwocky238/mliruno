#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.ARM.GraphEntryPoint @graph, @var1, @var2`
#[mlir::op(
    "spirv.ARM.GraphEntryPoint",
    custom,
    ods("fn" = C::FlatSymbolRef)
)]
pub struct GraphEntryPointARMOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for GraphEntryPointARMOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Attribute::Array(vars), true) = (&self.interface, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {}", self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::Sep(vars, ", "))?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for GraphEntryPointARMOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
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
        let state = GraphEntryPointARMOp::state(p, GraphEntryPointARMOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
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

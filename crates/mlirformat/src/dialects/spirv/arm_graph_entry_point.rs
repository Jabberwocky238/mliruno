#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ARM.GraphEntryPoint @graph, @var1, @var2`
#[mlir::op("spirv.ARM.GraphEntryPoint", custom, ods("fn" = C::FlatSymbolRef))]
pub struct GraphEntryPointARMOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl crate::op::Print for GraphEntryPointARMOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Attribute::Array(vars), true) = (&self.interface, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {}", self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::print::Sep(vars, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::op::Parse for GraphEntryPointARMOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let op = GraphEntryPointARMOp { fn_, interface: Attribute::Array(vars), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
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

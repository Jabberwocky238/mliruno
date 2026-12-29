use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{Cursor, ParseError, Printer, mlir};
use crate::dialects::gpu::CompilationTarget;

/// 为某个目标编译出的对象：`#gpu.object<#nvvm.target, properties = {..}, "..">`
#[mlir::attr("gpu.object")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Object {
    pub target: Attr,
    pub format: CompilationTarget,
    /// 内容，字符串
    pub object: Attr,
    pub properties: Option<Attr>,
    pub kernels: Option<Attr>,
}

impl Object {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut x = Object { target: p.attr()?, format: CompilationTarget::fatbin, object: Attr::UNIT, properties: None, kernels: None };
        p.expect(",")?;
        for (key, slot) in [("properties", &mut x.properties), ("kernels", &mut x.kernels)] {
            if p.eat_kw(key) {
                p.expect("=")?;
                *slot = Some(p.attr()?);
                p.expect(",")?;
            }
        }
        if !p.at_lit("\"") {
            let w = p.ident()?;
            let Some(f) = crate::Cases::from_word(w) else { return p.err("expected keyword to be one of: offload, assembly, bin, fatbin") };
            x.format = f;
            p.expect("=")?;
        }
        if !p.at_lit("\"") {
            return p.err("expected a string");
        }
        x.object = p.attr()?;
        p.expect(">")?;
        Ok(x)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push('<');
        out.push_str(&Printer::attr_text(ctx, self.target));
        for (key, x) in [("properties", self.properties), ("kernels", self.kernels)] {
            if let Some(a) = x {
                out.push_str(&alloc::format!(", {key} = {}", Printer::attr_text(ctx, a)));
            }
        }
        out.push_str(", ");
        if self.format != CompilationTarget::fatbin {
            out.push_str(&alloc::format!("{} = ", crate::Cases::word(self.format)));
        }
        out.push_str(&Printer::attr_text(ctx, self.object));
        out.push('>');
    }
}

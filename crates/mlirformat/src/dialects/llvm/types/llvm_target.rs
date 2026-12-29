use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use crate::traits::LlvmTy;

/// target 扩展类型 `!llvm.target<"spirv.Image", void, 1, 0>`
#[mlir::ty("llvm.target")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmTarget {
    pub name: String,
    pub types: Vec<Ty>,
    pub ints: Vec<u32>,
}

impl LlvmTarget {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut t = Self { name: p.string()?, types: Vec::new(), ints: Vec::new() };
        while p.eat(",") {
            p.ws();
            // 类型都在整数前面
            if p.peek().is_some_and(|c| c.is_ascii_digit()) {
                t.ints.push(p.number()?);
            } else if t.ints.is_empty() {
                t.types.push(LlvmTy::parse(p)?);
            } else {
                return p.err("expected integer parameter");
            }
        }
        p.expect(">")?;
        Ok(t)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Printer::quoted(&self.name)));
        self.types.iter().for_each(|&t| out.push_str(&format!(", {}", LlvmTy::text(ctx, t))));
        self.ints.iter().for_each(|n| out.push_str(&format!(", {n}")));
        out.push('>');
    }
}

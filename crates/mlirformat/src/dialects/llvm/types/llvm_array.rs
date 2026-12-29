use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, mlir};
use crate::traits::LlvmTy;

/// `!llvm.array<len x elem>`
#[mlir::ty("llvm.array")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmArray {
    pub len: u64,
    pub elem: Ty,
}

impl LlvmArray {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let len = p.number()?;
        p.expect("x")?;
        let elem = LlvmTy::parse(p)?;
        p.expect(">")?;
        Ok(Self { len, elem })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{} x {}>", self.len, LlvmTy::text(ctx, self.elem)));
    }
}

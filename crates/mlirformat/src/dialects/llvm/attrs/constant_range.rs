use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Ty};

use crate::{ApInt, Cursor, ParseError, Printer, Shaped, mlir};

/// 整数的取值范围 `[lower, upper)`：`#llvm.constant_range<i32, 0, 32>`
#[mlir::attr("llvm.constant_range")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ConstantRange {
    /// 两端的类型
    pub ty: Ty,
    pub lower: ApInt,
    pub upper: ApInt,
}

impl ConstantRange {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let ty = p.ty()?;
        let Some((w, _)) = Shaped::int_width_of(ty, p.ctx()) else { return p.err("expected integer type") };
        let mut bound = || -> Result<ApInt, ParseError> {
            p.expect(",")?;
            p.ws();
            let neg = p.eat("-");
            let v: i128 = p.number()?;
            Ok(ApInt::new(w, if neg { -v } else { v }))
        };
        let x = Self { ty, lower: bound()?, upper: bound()? };
        p.expect(">")?;
        Ok(x)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}, {}, {}>", Printer::type_text(ctx, self.ty), self.lower.signed(), self.upper.signed()));
    }
}

impl Default for ConstantRange {
    fn default() -> Self {
        Self { ty: Ty::I1, lower: ApInt::zero(1), upper: ApInt::zero(1) }
    }
}

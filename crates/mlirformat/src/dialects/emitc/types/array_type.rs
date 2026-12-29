use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};

/// C 数组 `!emitc.array<2x3xi32>`
#[mlir::ty("emitc.array")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayType {
    pub shape: Vec<i64>,
    pub elem: Ty,
}

impl ArrayType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let (shape, elem) = p.shape_and_elem()?;
        p.expect(">")?;
        Ok(Self { shape, elem })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}>", Printer::shape_and_elem(ctx, &self.shape, self.elem)));
    }
}

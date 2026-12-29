use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use super::{float, range};

/// 按分位数存的类型 `!quant.quantile<ui4:f32, {-1.0,0.0,1.0}, <0:2>>`
#[mlir::ty("quant.quantile")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantile {
    pub storage: Ty,
    pub quantile: Ty,
    pub quantiles: Vec<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

impl Quantile {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let storage = p.ty()?;
        p.expect(":")?;
        let quantile = p.ty()?;
        p.expect(",")?;
        p.expect("{")?;
        let quantiles = p.list("}", float)?;
        let mut bounds = None;
        if p.eat(",") {
            p.expect("<")?;
            bounds = Some(range(p)?);
        }
        p.expect(">")?;
        Ok(Self { storage, quantile, quantiles, min: bounds.map(|b| b.0), max: bounds.map(|b| b.1) })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}:{}, {{{}}}", Printer::type_text(ctx, self.storage), Printer::type_text(ctx, self.quantile), self.quantiles.join(",")));
        if let (Some(lo), Some(hi)) = (self.min, self.max) {
            out.push_str(&format!(", <{lo}:{hi}>"));
        }
        out.push('>');
    }
}

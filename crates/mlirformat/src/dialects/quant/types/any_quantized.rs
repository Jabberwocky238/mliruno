use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use super::{Storage, expressed};

/// `!quant.any<i8<-8:7>:f32>`
#[mlir::ty("quant.any")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyQuantized {
    pub signed: bool,
    pub storage: Ty,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Option<Ty>,
}

impl AnyQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let s = Storage::parse(p)?;
        let expressed = if p.eat(":") { Some(expressed(p)?) } else { None };
        p.expect(">")?;
        Ok(Self { signed: s.signed, storage: s.ty, min: s.bounds.map(|b| b.0), max: s.bounds.map(|b| b.1), expressed })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Storage::text(ctx, self.signed, self.storage, (self.min, self.max))));
        if let Some(t) = self.expressed {
            out.push_str(&format!(":{}", Printer::type_text(ctx, t)));
        }
        out.push('>');
    }
}

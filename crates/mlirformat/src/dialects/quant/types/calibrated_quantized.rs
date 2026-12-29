use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use super::{expressed, float};

/// `!quant.calibrated<f32<-0.998:1.2321>>`
#[mlir::ty("quant.calibrated")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibratedQuantized {
    pub expressed: Ty,
    pub min: String,
    pub max: String,
}

impl CalibratedQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let expressed = expressed(p)?;
        p.expect("<")?;
        let min = float(p)?;
        p.expect(":")?;
        let max = float(p)?;
        p.expect(">")?;
        p.expect(">")?;
        Ok(Self { expressed, min, max })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}<{}:{}>>", Printer::type_text(ctx, self.expressed), self.min, self.max));
    }
}

use super::*;

/// `emitc.include <"stdio.h">`（标准头文件）或 `emitc.include "myheader.h"`
#[mlir::op("emitc.include")]
pub struct IncludeOp {
    pub include: String,
    pub is_standard_include: bool,
}

impl<'a> IRParse<'a> for IncludeOp {
    fn ir_parse(_: &Context, _: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let is_standard_include = p.eat("<");
        p.ws();
        let include = String::from(p.string()?);
        if is_standard_include {
            p.expect(">")?;
        }
        Ok(IncludeOp { include, is_standard_include, attrs: Vec::new() })
    }
}

impl IRPrint for IncludeOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, _: &Printer<'_>) -> String {
        let s = Attribute::Str { lit: mlircontext::Str::from(self.include.as_str()), ty: None };
        if self.is_standard_include { format!(" <{s}>") } else { format!(" {s}") }
    }
}

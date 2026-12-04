#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ExecutionModeId @fn "LocalSizeId" @x, @y, @z` (SPIRVOps.cpp): the values symbols
#[mlir::op("spirv.ExecutionModeId", custom)]
pub struct ExecutionModeIdOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

impl crate::common::Print for ExecutionModeIdOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || !values.iter().all(|v| matches!(v, Attribute::SymbolRef(s) if s.len() == 1)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} {} ", self.fn_, Attribute::str(mode))?;
        for (i, v) in values.iter().enumerate() {
            write!(p, "{}{v}", if i > 0 { ", " } else { "" })?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ExecutionModeIdOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        loop {
            let v = p.attr()?;
            if !matches!(&v, Attribute::SymbolRef(s) if s.len() == 1) {
                return p.err("invalid kind of attribute specified");
            }
            values.push(v);
            if !p.eat(",") {
                break;
            }
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let op = ExecutionModeIdOp { fn_, execution_mode, values: Attribute::Array(values), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

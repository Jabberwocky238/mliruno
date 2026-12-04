#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.import_global "name" from "module" as @g mutable : i32` (WasmSSAOps.cpp): no
/// attribute dictionary (an op with more is generic)
#[mlir::op("wasmssa.import_global", custom, ods("sym_name" = C::Str, "moduleName" = C::Str, "importName" = C::Str, "isMutable" = C::Unit))]
pub struct GlobalImportOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "moduleName")]
    pub module_name: Attribute<'a>,
    #[attr(name = "importName")]
    pub import_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "isMutable")]
    pub is_mutable: bool,
}

impl crate::common::Print for GlobalImportOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        use crate::common::Op;
        use core::fmt::Write;
        let (Some(name), Some(module), Some(sym), Attribute::Type(t), true) = (str_of(&self.import_name), str_of(&self.module_name), str_of(&self.sym_name), &self.type_, self.attrs.is_empty()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        write!(p, " \"{name}\" from \"{module}\" as @{sym}")?;
        if self.is_mutable {
            p.write_str(" mutable")?;
        }
        write!(p, " : {t}")
    }
}

impl crate::common::Parse for GlobalImportOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        use crate::common::Op;
        let import_name = Attribute::Str { lit: p.string()?.into(), ty: None };
        p.expect_lit("from")?;
        let module_name = Attribute::Str { lit: p.string()?.into(), ty: None };
        p.expect_lit("as")?;
        let sym_name = Attribute::Str { lit: p.sym_name()?.into(), ty: None };
        // a keyword or string other than `mutable` (a visibility, `nested`) MLIR reads and drops
        p.ws();
        let is_mutable = match p.peek() {
            Some(b'"') => p.string().map(|s| s == "mutable")?,
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => p.ident()? == "mutable",
            _ => false,
        };
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let op = GlobalImportOp { sym_name, module_name, import_name, type_, is_mutable, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

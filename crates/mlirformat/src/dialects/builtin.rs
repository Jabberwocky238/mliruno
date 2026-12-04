use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::RegionId;
use crate::Type;
use crate::ValueId;
use crate::mlir;

#[mlir::op("builtin.module", custom, traits(AffineScope, HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable))]
pub struct ModuleOp<'a> {
    pub sym_name: Option<String>,
    pub sym_visibility: Option<String>,
    pub body: RegionId,
}

impl Print for ModuleOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if let Some(name) = &self.sym_name {
            p.write_char(' ')?;
            p.sym_name(name)?;
        }
        let mut attrs = self.attrs.clone();
        if let Some(v) = &self.sym_visibility {
            let at = attrs.partition_point(|a| *a.name < *"sym_visibility");
            attrs.insert(at, NamedAttr { name: "sym_visibility".into(), value: Some(Attribute::Str { lit: v.clone().into(), ty: None }) });
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region_in(Some("builtin"), self.body, false)?;
        p.loc(&self.loc)
    }
}

impl Parse for ModuleOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = if p.at(b'@') { Some(p.sym_name()?) } else { None };
        let mut attrs: Vec<NamedAttr<'_>> = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let sym_visibility = attrs.iter().position(|a| a.name == "sym_visibility").and_then(|i| match attrs.remove(i).value {
            Some(Attribute::Str { lit, .. }) => Some(String::from(&*lit)),
            _ => None,
        });
        let body = p.region_in(Some("builtin"))?;
        p.ensure_block(body, "bb0");
        let loc = p.opt_loc()?;
        Self::owned(ModuleOp { sym_name, sym_visibility, body, attrs, loc }, p)
    }
}

#[mlir::op(
    "builtin.unrealized_conversion_cast",
    format = "($inputs^ `:` type($inputs))? `to` type($outputs) attr-dict",
    results(outputs)
)]
pub struct UnrealizedConversionCast<'a> {
    #[slot(input_types)]
    pub inputs: Vec<ValueId>,
    pub input_types: Vec<Type<'a>>,
    pub outputs: Vec<Type<'a>>,
}

#[mlir::dialect(
    "builtin",
    ops = [ModuleOp, UnrealizedConversionCast]
)]
pub struct BuiltinDialect;

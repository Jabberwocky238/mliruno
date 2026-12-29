use super::*;

use super::common::{parse_common, print_common};

/// `llvm.mlir.alias linkage visibility? thread_local? unnamed_addr? @name attr-dict : type { 初值 }`。
/// 手写，照 MLIR `AliasOp::parse` / `print`。
#[mlir::op(
    "llvm.mlir.alias",
    traits(IsIsolatedFromAbove, SingleBlock, TypeAttr(alias_type), StrAttr(sym_name))
)]
pub struct AliasOp {
    pub alias_type: Attribute<'static>,
    pub sym_name: Attribute<'static>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'static>,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub initializer: RegionId,
}

impl<'a> IRParse<'a> for AliasOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let c = parse_common(p, false)?;
        p.ws();
        let name = String::from(p.symbol_name()?);
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let initializer = p.region(ctx, ssa)?;
        let mut op = AliasOp {
            alias_type: Attribute::Type(ssa.interners().legacy_type(ty).clone()),
            sym_name: Attribute::Str { lit: Str::Owned(name), ty: None },
            linkage: c.linkage,
            thread_local_: c.thread_local,
            unnamed_addr: Some(c.unnamed_addr),
            visibility_: Some(c.visibility),
            initializer,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for AliasOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let common = print_common(&self.linkage, self.visibility_.unwrap_or(Visibility::Default), self.thread_local_, self.unnamed_addr.unwrap_or(UnnamedAddr::None));
        let mut out = String::from(" ");
        out.push_str(&common.unwrap_or_else(|| alloc::format!("{} ", self.linkage)));
        let name = match &self.sym_name {
            Attribute::Str { lit, .. } => lit.to_string(),
            a => alloc::format!("{a}"),
        };
        out.push_str(&crate::Printer::symbol_text(&name));
        out.push_str(&p.attr_dict(&self.__attrs_with_props(ssa.interners(), &["sym_name", "alias_type", "linkage", "unnamed_addr", "thread_local_", "visibility_"]), &[]));
        let ty = match &self.alias_type {
            Attribute::Type(t) => alloc::format!("{t}"),
            a => alloc::format!("{a}"),
        };
        out.push_str(&alloc::format!(" : {ty} "));
        out.push_str(&p.region(ctx, ssa, self.initializer, false));
        out
    }
}

/// 符号：链接属性取 `linkage` 字段
impl crate::Symbol for AliasOp {
    #[inline]
    fn name(&self) -> &str {
        match &self.sym_name {
            mlircontext::Attribute::Str { lit, .. } => lit,
            _ => "",
        }
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        super::common::dialect_word(&self.linkage, "llvm.linkage").and_then(<crate::Linkage as crate::Cases>::from_word).unwrap_or(crate::Linkage::External)
    }
}

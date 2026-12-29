use super::*;

use mlircontext::{Attr, AttrData};

use super::common::{parse_common, print_common};
use crate::Body;
use crate::traits::LlvmTy;

/// `llvm.mlir.alias linkage visibility? thread_local? unnamed_addr? @name attr-dict : type { 初值 }`。
/// 手写，照 MLIR `AliasOp::parse` / `print`。
#[mlir::op(
    "llvm.mlir.alias",
    traits(IsIsolatedFromAbove, SingleBlock, TypeAttr(alias_type), StrAttr(sym_name))
)]
pub struct AliasOp {
    pub alias_type: Attr,
    pub sym_name: Attr,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attr,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub initializer: RegionId,
}

impl<'a> IRParse<'a> for AliasOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let c = parse_common(p, false)?;
        p.ws();
        let name = p.symbol_name()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let initializer = p.region(ctx, ssa)?;
        let mut op = AliasOp {
            alias_type: ssa.cfg().interners().attr(AttrData::Type(ty)),
            sym_name: Body::str_attr(ssa.cfg().interners(), &name),
            linkage: c.linkage,
            thread_local_: c.thread_local,
            unnamed_addr: Some(c.unnamed_addr),
            visibility_: Some(c.visibility),
            initializer,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for AliasOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let common = print_common(ssa.cfg().interners(), self.linkage, self.visibility_.unwrap_or(Visibility::Default), self.thread_local_, self.unnamed_addr.unwrap_or(UnnamedAddr::None));
        let mut out = String::from(" ");
        out.push_str(&common.unwrap_or_else(|| alloc::format!("{} ", Printer::attr_text(ssa.cfg().interners(), self.linkage))));
        let name = Body::str(ssa.cfg().interners(), self.sym_name).map_or_else(|| Printer::attr_text(ssa.cfg().interners(), self.sym_name), String::from);
        out.push_str(&Printer::symbol_text(&name));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.__attrs_with_props(ssa.cfg().interners(), &["sym_name", "alias_type", "linkage", "unnamed_addr", "thread_local_", "visibility_"]), &[]));
        let ty = Printer::attr_text(ssa.cfg().interners(), self.alias_type);
        out.push_str(&alloc::format!(" : {ty} "));
        out.push_str(&p.region(ctx, ssa, self.initializer, false));
        out
    }
}

/// 符号：链接属性取 `linkage` 字段
impl crate::Symbol for AliasOp {
    #[inline]
    fn name<'s>(&'s self, itn: &'s mlircontext::Interners) -> &'s str {
        Body::str(itn, self.sym_name).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self, itn: &mlircontext::Interners) -> crate::Linkage {
        LlvmTy::dialect_word(itn, self.linkage, "llvm.linkage").and_then(<crate::Linkage as crate::Cases>::from_word).unwrap_or(crate::Linkage::External)
    }
}

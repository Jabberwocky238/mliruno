use super::*;

use mlircontext::{Attr, AttrData};

use super::common::dialect_attr;
use crate::{Body, Cases};
use crate::traits::LlvmTy;

/// `llvm.mlir.ifunc linkage visibility? unnamed_addr? @name : ifunc-type, resolver-type @resolver attr-dict`。
/// 手写：上游格式里有 `custom<LLVMLinkage>`。
#[mlir::op(
    "llvm.mlir.ifunc",
    traits(IsIsolatedFromAbove, StrAttr(sym_name), TypeAttr(i_func_type), TypeAttr(resolver_type), ConfinedAttr<I32Attr, IntNonNegative>(address_space), IFuncLinkage(linkage))
)]
pub struct IFuncOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    pub i_func_type: Attr,
    pub resolver: Attr,
    pub resolver_type: Attr,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attr,
    pub dso_local: bool,
    #[attr(int = "i32", default = "0")]
    pub address_space: Option<Attr>,
    #[attr(default = "0")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
}

impl<'a> IRParse<'a> for IFuncOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut linkage = dialect_attr(p.interners(), "llvm.linkage", "external");
        let (mut visibility, mut unnamed_addr, mut stage) = (Visibility::Default, UnnamedAddr::None, 0);
        loop {
            p.ws();
            if p.peek() == Some(b'@') {
                break;
            }
            let w = p.ident()?;
            if stage < 1 && !matches!(w, "hidden" | "protected" | "unnamed_addr" | "local_unnamed_addr") {
                linkage = dialect_attr(p.interners(), "llvm.linkage", w);
                stage = 1;
            } else if stage < 2 && let Some(v) = Visibility::from_word(w) {
                visibility = v;
                stage = 2;
            } else if stage < 3 && let Some(u) = UnnamedAddr::from_word(w) {
                unnamed_addr = u;
                stage = 3;
            } else {
                return p.err(alloc::format!("unexpected `{w}`"));
            }
        }
        let sym_name = Body::str_attr(ssa.cfg().interners(), &p.symbol_name()?);
        p.expect(":")?;
        let i_func_type = ssa.cfg().interners().attr(AttrData::Type(p.ty()?));
        p.expect(",")?;
        let resolver_type = ssa.cfg().interners().attr(AttrData::Type(p.ty()?));
        let resolver = p.attr()?;
        let dict = p.opt_dict()?;
        let mut op = IFuncOp {
            sym_name,
            i_func_type,
            resolver,
            resolver_type,
            linkage,
            unnamed_addr: Some(unnamed_addr),
            visibility_: Some(visibility),
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for IFuncOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        out.push_str(LlvmTy::dialect_word(ssa.cfg().interners(), self.linkage, "llvm.linkage").unwrap_or("external"));
        out.push(' ');
        for w in [self.visibility_.unwrap_or(Visibility::Default).word(), self.unnamed_addr.unwrap_or(UnnamedAddr::None).word()] {
            if !w.is_empty() {
                out.push_str(w);
                out.push(' ');
            }
        }
        let text = |a: Attr| Printer::attr_text(ssa.cfg().interners(), a);
        let name = Body::str(ssa.cfg().interners(), self.sym_name).map_or_else(|| text(self.sym_name), Printer::symbol_text);
        out.push_str(&alloc::format!("{name} : {}, {} {}", text(self.i_func_type), text(self.resolver_type), text(self.resolver)));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.__attrs_with_props(ssa.cfg().interners(), &["sym_name", "i_func_type", "resolver", "resolver_type", "linkage", "unnamed_addr", "visibility_"]), &[]));
        out
    }
}

/// 符号：链接属性取 `linkage` 字段
impl crate::Symbol for IFuncOp {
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

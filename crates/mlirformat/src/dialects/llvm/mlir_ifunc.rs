use super::*;

use super::common::{dialect_attr, dialect_word};
use crate::Cases;

/// `llvm.mlir.ifunc linkage visibility? unnamed_addr? @name : ifunc-type, resolver-type @resolver attr-dict`。
/// 手写：上游格式里有 `custom<LLVMLinkage>`。
#[mlir::op(
    "llvm.mlir.ifunc",
    traits(IsIsolatedFromAbove, StrAttr(sym_name), TypeAttr(i_func_type), TypeAttr(resolver_type), ConfinedAttr<I32Attr, IntNonNegative>(address_space), IFuncLinkage(linkage))
)]
pub struct IFuncOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub i_func_type: Attribute<'static>,
    pub resolver: Attribute<'static>,
    pub resolver_type: Attribute<'static>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'static>,
    pub dso_local: bool,
    #[attr(int = "i32", default = "0")]
    pub address_space: Option<Attribute<'static>>,
    #[attr(default = "0")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
}

impl<'a> IRParse<'a> for IFuncOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut linkage = dialect_attr("llvm.linkage", "external");
        let (mut visibility, mut unnamed_addr, mut stage) = (Visibility::Default, UnnamedAddr::None, 0);
        loop {
            p.ws();
            if p.peek() == Some(b'@') {
                break;
            }
            let w = p.ident()?;
            if stage < 1 && !matches!(w, "hidden" | "protected" | "unnamed_addr" | "local_unnamed_addr") {
                linkage = dialect_attr("llvm.linkage", w);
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
        let sym_name = Attribute::Str { lit: Str::Owned(String::from(p.symbol_name()?)), ty: None };
        p.expect(":")?;
        let i_func_type = {
            let t = p.ty()?;
            Attribute::Type(ssa.interners().legacy_type(t).clone())
        };
        p.expect(",")?;
        let resolver_type = {
            let t = p.ty()?;
            Attribute::Type(ssa.interners().legacy_type(t).clone())
        };
        let resolver = p.attr()?.into_static();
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
        if let Err(e) = op.__absorb_attrs(ssa.interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for IFuncOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        out.push_str(dialect_word(&self.linkage, "llvm.linkage").unwrap_or("external"));
        out.push(' ');
        for w in [self.visibility_.unwrap_or(Visibility::Default).word(), self.unnamed_addr.unwrap_or(UnnamedAddr::None).word()] {
            if !w.is_empty() {
                out.push_str(w);
                out.push(' ');
            }
        }
        let ty = |a: &Attribute<'static>| match a {
            Attribute::Type(t) => alloc::format!("{t}"),
            a => alloc::format!("{a}"),
        };
        let name = match &self.sym_name {
            Attribute::Str { lit, .. } => crate::Printer::symbol_text(lit),
            a => alloc::format!("{a}"),
        };
        out.push_str(&alloc::format!("{name} : {}, {} {}", ty(&self.i_func_type), ty(&self.resolver_type), self.resolver));
        out.push_str(&p.attr_dict(&self.__attrs_with_props(ssa.interners(), &["sym_name", "i_func_type", "resolver", "resolver_type", "linkage", "unnamed_addr", "visibility_"]), &[]));
        out
    }
}

/// 符号：链接属性取 `linkage` 字段
impl crate::Symbol for IFuncOp {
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

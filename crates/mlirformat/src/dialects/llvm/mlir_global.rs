use super::*;

use mlircontext::{Attr, AttrData, Interners};

use super::common::{parse_common, print_common, str_len, take, with_props};
use crate::Body;
use crate::traits::LlvmTy;

/// `llvm.mlir.global linkage? visibility? thread_local? unnamed_addr? constant? @x(value?) (comdat(@c))? attr-dict (: type region?)?`
///
/// 简单常量直接写在括号里；复杂初值写在初值 region 里，以 `llvm.return` 结束。字符串全局量可以省略类型（`!llvm.array<N x i8>`）。
/// 手写，照 MLIR `GlobalOp::parse` / `print`。
#[mlir::op(
    "llvm.mlir.global",
    traits(IsIsolatedFromAbove, SingleBlock, I64Attr(alignment), ConfinedAttr<I32Attr, IntNonNegative>(addr_space), StrAttr(section), ArrayAttr(target_specific_attrs))
)]
pub struct GlobalOp {
    #[attr]
    pub global_type: Ty,
    pub constant: bool,
    pub sym_name: String,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attr,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub externally_initialized: bool,
    pub value: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    #[attr(int = "i32", default = "0")]
    pub addr_space: Option<Attr>,
    pub unnamed_addr: Option<UnnamedAddr>,
    pub section: Option<Attr>,
    pub comdat: Option<Attr>,
    pub dbg_exprs: Option<Attr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub target_specific_attrs: Option<Attr>,
    pub initializer: RegionId,
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let c = parse_common(p, true)?;
        p.ws();
        let sym_name = p.symbol_name()?;
        p.expect("(")?;
        let value = if p.eat(")") {
            None
        } else {
            // 不带类型的数：MLIR 的 parseAttribute 给它缺省类型（f64、i64）
            let v = p.attr()?;
            let itn = p.interners();
            let v = match itn.attr_data(v) {
                AttrData::Float { ty: None, .. } => Body::retyped(itn, v, Some(Ty::F64)),
                AttrData::Int { ty: None, .. } | AttrData::WideInt { ty: None, .. } => Body::retyped(itn, v, Some(Ty::I64)),
                _ => v,
            };
            p.expect(")")?;
            Some(v)
        };
        let comdat = if p.eat_kw("comdat") {
            p.expect("(")?;
            let c = p.attr()?;
            p.expect(")")?;
            Some(c)
        } else {
            None
        };
        let mut attrs = p.opt_dict()?;
        let (global_type, initializer) = if p.eat(":") {
            let t = p.ty()?;
            p.ws();
            let r = if p.peek() == Some(b'{') { p.region(ctx, ssa)? } else { p.empty_region(ssa) };
            (t, r)
        } else if let Some(text) = value.and_then(|v| Body::str(ssa.cfg().interners(), v)) {
            (crate::Cursor::parse_type(ssa.cfg().interners(), &alloc::format!("!llvm.array<{} x i8>", str_len(text)))?, p.empty_region(ssa))
        } else {
            return p.err("type can only be omitted for string globals");
        };
        let itn = ssa.cfg().interners();
        Ok(GlobalOp {
            global_type,
            constant: c.constant,
            sym_name,
            linkage: c.linkage,
            dso_local: take_flag(itn, &mut attrs, "dso_local"),
            thread_local_: c.thread_local,
            externally_initialized: take_flag(itn, &mut attrs, "externally_initialized"),
            value,
            alignment: take(itn, &mut attrs, "alignment"),
            addr_space: Some(take(itn, &mut attrs, "addr_space").unwrap_or_else(|| Body::int_attr(itn, 0, Ty::I32))),
            unnamed_addr: Some(c.unnamed_addr),
            section: take(itn, &mut attrs, "section"),
            comdat,
            dbg_exprs: take(itn, &mut attrs, "dbg_exprs"),
            visibility_: Some(c.visibility),
            target_specific_attrs: take(itn, &mut attrs, "target_specific_attrs"),
            initializer,
            attrs,
        })
    }
}

/// 取出 unit 属性 `name`：有就是真
fn take_flag(itn: &Interners, attrs: &mut Vec<(Sym, Attr)>, name: &str) -> bool {
    match attrs.iter().position(|&(n, _)| itn.sym_str(n) == name) {
        Some(i) => {
            attrs.remove(i);
            true
        }
        None => false,
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let string = self.value.is_some_and(|v| Body::str(ssa.cfg().interners(), v).is_some());
        let common = print_common(ssa.cfg().interners(), self.linkage, self.visibility_.unwrap_or(Visibility::Default), self.thread_local_, self.unnamed_addr.unwrap_or(UnnamedAddr::None));
        let mut out = String::from(" ");
        // 链接属性不是 `#llvm.linkage<..>` 时 MLIR 也照样打印 custom 形式；这里退回到原样写出属性
        out.push_str(&common.unwrap_or_else(|| alloc::format!("{} ", Printer::attr_text(ssa.cfg().interners(), self.linkage))));
        if self.constant {
            out.push_str("constant ");
        }
        out.push_str(&crate::Printer::symbol_text(&self.sym_name));
        out.push('(');
        if let Some(v) = &self.value {
            out.push_str(&Printer::attr_text(ssa.cfg().interners(), *v));
        }
        out.push(')');
        if let Some(c) = &self.comdat {
            out.push_str(&alloc::format!(" comdat({})", Printer::attr_text(ssa.cfg().interners(), *c)));
        }
        // 写在 attr-dict 里、实际是 property 的项
        let unit = |on: bool| on.then_some(Attr::UNIT);
        let dict = with_props(
            ssa.cfg().interners(),
            &self.attrs,
            &[
                ("addr_space", self.addr_space),
                ("alignment", self.alignment),
                ("dbg_exprs", self.dbg_exprs),
                ("dso_local", unit(self.dso_local)),
                ("externally_initialized", unit(self.externally_initialized)),
                ("section", self.section),
                ("target_specific_attrs", self.target_specific_attrs),
            ],
        );
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &dict, &[]));
        let empty = ssa.region(self.initializer).blocks().is_empty();
        if !string || !empty {
            out.push_str(&alloc::format!(" : {}", Printer::type_text(ssa.cfg().interners(), self.global_type)));
            if !empty {
                out.push(' ');
                out.push_str(&p.region(ctx, ssa, self.initializer, false));
            }
        }
        out
    }
}

/// 符号：链接属性取 `linkage` 字段
impl crate::Symbol for GlobalOp {
    #[inline]
    fn name<'s>(&'s self, _: &'s mlircontext::Interners) -> &'s str {
        &self.sym_name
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

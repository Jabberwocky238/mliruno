use super::*;

use super::common::{parse_common, print_common, str_len, take, with_props};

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
    pub global_type: Type<'static>,
    pub constant: bool,
    pub sym_name: String,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'static>,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub externally_initialized: bool,
    pub value: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0")]
    pub addr_space: Option<Attribute<'static>>,
    pub unnamed_addr: Option<UnnamedAddr>,
    pub section: Option<Attribute<'static>>,
    pub comdat: Option<Attribute<'static>>,
    pub dbg_exprs: Option<Attribute<'static>>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub target_specific_attrs: Option<Attribute<'static>>,
    pub initializer: RegionId,
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let c = parse_common(p, true)?;
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        p.expect("(")?;
        let value = if p.eat(")") {
            None
        } else {
            // 不带类型的数：MLIR 的 parseAttribute 给它缺省类型（f64、i64）
            let v = match p.attr()?.into_static() {
                Attribute::Float { lit, ty: None } => Attribute::Float { lit, ty: Some(Type::Float(mlircontext::FloatKind::F64)) },
                Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(Type::int(64)) },
                v => v,
            };
            p.expect(")")?;
            Some(v)
        };
        let comdat = if p.eat_kw("comdat") {
            p.expect("(")?;
            let c = p.attr()?.into_static();
            p.expect(")")?;
            Some(c)
        } else {
            None
        };
        let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let (global_type, initializer) = if p.eat(":") {
            let t = p.ty()?.into_static();
            p.ws();
            let r = if p.peek() == Some(b'{') { p.region(ctx, ssa)? } else { p.empty_region(ssa) };
            (t, r)
        } else if let Some(Attribute::Str { lit, .. }) = &value {
            (crate::text::parse_type(&alloc::format!("!llvm.array<{} x i8>", str_len(lit)))?, p.empty_region(ssa))
        } else {
            return p.err("type can only be omitted for string globals");
        };
        let flag = |attrs: &mut Vec<NamedAttr<'static>>, n| take_flag(attrs, n);
        Ok(GlobalOp {
            global_type,
            constant: c.constant,
            sym_name,
            linkage: c.linkage,
            dso_local: flag(&mut attrs, "dso_local"),
            thread_local_: c.thread_local,
            externally_initialized: flag(&mut attrs, "externally_initialized"),
            value,
            alignment: take(&mut attrs, "alignment"),
            addr_space: Some(take(&mut attrs, "addr_space").unwrap_or_else(|| Attribute::of_int(i128::from(0), Type::int(32)))),
            unnamed_addr: Some(c.unnamed_addr),
            section: take(&mut attrs, "section"),
            comdat,
            dbg_exprs: take(&mut attrs, "dbg_exprs"),
            visibility_: Some(c.visibility),
            target_specific_attrs: take(&mut attrs, "target_specific_attrs"),
            initializer,
            attrs,
        })
    }
}

/// 取出 unit 属性 `name`：有就是真
fn take_flag(attrs: &mut Vec<NamedAttr<'static>>, name: &str) -> bool {
    match attrs.iter().position(|a| &*a.name == name) {
        Some(i) => {
            attrs.remove(i);
            true
        }
        None => false,
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let string = matches!(self.value, Some(Attribute::Str { .. }));
        let common = print_common(&self.linkage, self.visibility_.unwrap_or(Visibility::Default), self.thread_local_, self.unnamed_addr.unwrap_or(UnnamedAddr::None));
        let mut out = String::from(" ");
        // 链接属性不是 `#llvm.linkage<..>` 时 MLIR 也照样打印 custom 形式；这里退回到原样写出属性
        out.push_str(&common.unwrap_or_else(|| alloc::format!("{} ", self.linkage)));
        if self.constant {
            out.push_str("constant ");
        }
        out.push_str(&crate::Printer::symbol_text(&self.sym_name));
        out.push('(');
        if let Some(v) = &self.value {
            out.push_str(&alloc::format!("{v}"));
        }
        out.push(')');
        if let Some(c) = &self.comdat {
            out.push_str(&alloc::format!(" comdat({c})"));
        }
        // 写在 attr-dict 里、实际是 property 的项
        let unit = |on: bool| on.then_some(Attribute::Unit);
        let dict = with_props(
            &self.attrs,
            &[
                ("addr_space", self.addr_space.clone()),
                ("alignment", self.alignment.clone()),
                ("dbg_exprs", self.dbg_exprs.clone()),
                ("dso_local", unit(self.dso_local)),
                ("externally_initialized", unit(self.externally_initialized)),
                ("section", self.section.clone()),
                ("target_specific_attrs", self.target_specific_attrs.clone()),
            ],
        );
        out.push_str(&p.attr_dict(&dict, &[]));
        let empty = ssa.region(self.initializer).blocks().is_empty();
        if !string || !empty {
            out.push_str(&alloc::format!(" : {}", self.global_type));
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
    fn name(&self) -> &str {
        &self.sym_name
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

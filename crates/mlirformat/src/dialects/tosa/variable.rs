use super::*;

use mlircontext::{Attr, AttrData, Dim, Context, TypeData};

use crate::{Shaped, Const};

/// `tosa.variable @name {attrs} : tensor<2x?x8xi32>`，或带初值 `tosa.variable @name = dense<-1> : tensor<..>`
///
/// 形状存在 `var_shape`（`dense<[2, -1, 8]> : tensor<3xindex>`，动态维写 `-1`），元素类型存在 `type`；
/// 写成张量类型，或由初值的类型推出（MLIR 的 `custom<VariableOpTypeOrInitialValue>`）。
#[mlir::op(
    "tosa.variable",
    traits(TypeAttr(type_))
)]
pub struct VariableOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    pub var_shape: Attr,
    #[name = "type"]
    pub type_: Attr,
    pub initial_value: Option<Attr>,
}

impl VariableOp {
    /// 变量的张量类型（MLIR 的 `getVariableType`）；`var_shape` / `type` 不合法时为 `None`
    pub fn variable_type(&self, ctx: &Context) -> Option<Ty> {
        join(ctx, self.var_shape, self.type_)
    }
}

/// 张量类型 → (`var_shape`, `type`)
fn split(p: &Cursor<'_, '_>, ctx: &Context, t: Ty) -> Result<(Attr, Attr), ParseError> {
    let Some(s) = Shaped::of(t, ctx).filter(|s| s.shape.is_some()) else { return p.err("expected a ranked tensor type") };
    let dims: Vec<i64> = s.shape.unwrap_or(&[]).iter().map(|d| if let Dim::Static(n) = d { *n } else { -1 }).collect();
    let body = match &dims[..] {
        [] => String::new(),
        [first, rest @ ..] if rest.iter().all(|d| d == first) => format!("{first}"),
        ds => format!("[{}]", ds.iter().map(|d| format!("{d}")).collect::<Vec<_>>().join(", ")),
    };
    let shape = crate::Cursor::parse_attr(ctx, &format!("dense<{body}> : tensor<{}xindex>", dims.len()))?;
    Ok((shape, ctx.attr(AttrData::Type(s.elem))))
}

/// (`var_shape`, `type`) → 张量类型；不合法时为 `None`
fn join(ctx: &Context, shape: Attr, elem: Attr) -> Option<Ty> {
    let body = Const::builtin(ctx, shape, "dense")?;
    let AttrData::Type(elem) = *ctx.attr_data(elem) else { return None };
    let n = Shaped::dims_of(ctx.attr_data(shape).own_type()?, ctx)?.first().copied()?;
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim().trim_start_matches('[').trim_end_matches(']');
    let mut vs: Vec<i64> = inner.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    if vs.len() == 1 && n != 1 {
        vs = alloc::vec![vs[0]; usize::try_from(n).ok()?];
    }
    let dims: Vec<i64> = vs.into_iter().map(|d| if d < 0 { Shaped::DYNAMIC } else { d }).collect();
    Some(ctx.ty(TypeData::Shaped { kind: mlircontext::ShapedKind::Tensor, shape: Some(dims.into_iter().map(Shaped::dim).collect()), elem, extras: Default::default() }))
}

/// 初值写出的类型；`true` / `false` 不写类型
fn written_type(ctx: &Context, a: Attr) -> Option<Ty> {
    match ctx.attr_data(a) {
        AttrData::Bool(_) => None,
        d => d.own_type(),
    }
}

impl<'a> IRParse<'a> for VariableOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = VariableOp { sym_name: Const::str_attr(ssa.ctx(), &p.symbol_name()?), ..Default::default() };
        op.attrs = p.opt_dict()?;
        let ty = if p.eat("=") {
            let a = p.attr()?;
            let Some(ty) = written_type(ssa.ctx(), a) else { return p.err("expected Typed attr") };
            op.initial_value = Some(a);
            ty
        } else {
            if !p.eat(":") {
                return p.err("expected type after colon");
            }
            p.ty()?
        };
        (op.var_shape, op.type_) = split(p, ssa.ctx(), ty)?;
        Ok(op)
    }
}

impl IRPrint for VariableOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ctx = ssa.ctx();
        let name = Const::str_of(ctx, self.sym_name).map_or_else(|| Printer::attr_text(ctx, self.sym_name), Printer::symbol_text);
        let mut out = format!(" {name}{}", p.attr_dict(ctx, &self.attrs, &[]));
        if self.initial_value.and_then(|a| written_type(ctx, a)).is_none() {
            match self.variable_type(ctx) {
                Some(t) => out.push_str(&format!(" : {}", Printer::type_text(ctx, t))),
                None => out.push_str(" : <<invalid>>"),
            }
        }
        if let Some(a) = self.initial_value {
            out.push_str(&format!(" = {}", Printer::attr_text(ctx, a)));
        }
        out
    }
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for VariableOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        Const::str_of(ctx, self.sym_name).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Context) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Context) -> crate::Linkage {
        crate::Linkage::External
    }
}

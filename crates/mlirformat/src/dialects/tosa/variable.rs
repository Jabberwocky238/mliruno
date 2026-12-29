use super::*;

use mlircontext::{Dim, Interners, TypeData};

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
    pub sym_name: Attribute<'static>,
    pub var_shape: Attribute<'static>,
    #[name = "type"]
    pub type_: Attribute<'static>,
    pub initial_value: Option<Attribute<'static>>,
}

impl VariableOp {
    /// 变量的张量类型（MLIR 的 `getVariableType`）；`var_shape` / `type` 不合法时为 `None`
    pub fn variable_type(&self, itn: &Interners) -> Option<Ty> {
        join(itn, &self.var_shape, &self.type_)
    }
}

/// 张量类型 → (`var_shape`, `type`)
fn split(p: &Cursor<'_, '_>, itn: &Interners, t: Ty) -> Result<(Attribute<'static>, Attribute<'static>), ParseError> {
    let Some(s) = crate::Shaped::of(t, itn).filter(|s| s.shape.is_some()) else { return p.err("expected a ranked tensor type") };
    let dims: Vec<i64> = s.shape.unwrap_or(&[]).iter().map(|d| if let Dim::Static(n) = d { *n } else { -1 }).collect();
    let body = match &dims[..] {
        [] => String::new(),
        [first, rest @ ..] if rest.iter().all(|d| d == first) => format!("{first}"),
        ds => format!("[{}]", ds.iter().map(|d| format!("{d}")).collect::<Vec<_>>().join(", ")),
    };
    let shape = crate::text::parse_attr(itn, &format!("dense<{body}> : tensor<{}xindex>", dims.len()))?;
    Ok((shape, Attribute::Type(itn.legacy_type(s.elem).clone())))
}

/// (`var_shape`, `type`) → 张量类型；不合法时为 `None`
fn join(itn: &Interners, shape: &Attribute<'_>, elem: &Attribute<'_>) -> Option<Ty> {
    let (Attribute::Builtin { name, body, ty: Some(ty) }, Attribute::Type(elem)) = (shape, elem) else { return None };
    if &**name != "dense" {
        return None;
    }
    let n = ty.dims()?.first().copied()?;
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim().trim_start_matches('[').trim_end_matches(']');
    let mut vs: Vec<i64> = inner.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    if vs.len() == 1 && n != 1 {
        vs = alloc::vec![vs[0]; usize::try_from(n).ok()?];
    }
    let dims: Vec<i64> = vs.into_iter().map(|d| if d < 0 { Dim::DYNAMIC } else { d }).collect();
    Some(itn.ty(TypeData::Shaped { kind: mlircontext::ShapedKind::Tensor, shape: Some(dims.into_iter().map(Dim::from).collect()), elem: itn.legacy_ty(elem), extras: Default::default() }))
}

impl<'a> IRParse<'a> for VariableOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = VariableOp { sym_name: Attribute::Str { lit: p.symbol()?.into(), ty: None }.into_static(), ..Default::default() };
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let ty = if p.eat("=") {
            let a = p.attr()?.into_static();
            let ty = match &a {
                Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } | Attribute::Str { ty: Some(t), .. } | Attribute::Builtin { ty: Some(t), .. } | Attribute::Extended { ty: Some(t), .. } => ssa.interners().legacy_ty(t),
                _ => return p.err("expected Typed attr"),
            };
            op.initial_value = Some(a);
            ty
        } else {
            if !p.eat(":") {
                return p.err("expected type after colon");
            }
            p.ty()?
        };
        (op.var_shape, op.type_) = split(p, ssa.interners(), ty)?;
        Ok(op)
    }
}

impl IRPrint for VariableOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let name = if let Attribute::Str { lit, .. } = &self.sym_name { crate::Printer::symbol_text(lit) } else { format!("{}", self.sym_name) };
        let mut out = format!(" {name}{}", p.attr_dict(&self.attrs, &[]));
        let typed = matches!(&self.initial_value, Some(Attribute::Int { ty: Some(_), .. } | Attribute::Float { ty: Some(_), .. } | Attribute::Str { ty: Some(_), .. } | Attribute::Builtin { ty: Some(_), .. } | Attribute::Extended { ty: Some(_), .. }));
        if !typed {
            match join(ssa.interners(), &self.var_shape, &self.type_) {
                Some(t) => out.push_str(&format!(" : {}", Printer::type_text(ssa.interners(), t))),
                None => out.push_str(" : <<invalid>>"),
            }
        }
        if let Some(a) = &self.initial_value {
            out.push_str(&format!(" = {a}"));
        }
        out
    }
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for VariableOp {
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
        crate::Linkage::External
    }
}

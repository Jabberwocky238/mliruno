use super::*;

/// `func.func [private] @name(%arg0: t {attrs}, ..) [-> (r {attrs}, ..)] [attributes {..}] [{ body }]`
///
/// 没有函数体（声明）时参数只写类型：`func.func private @f(i32) -> i32`。
#[mlir::op("func.func", default_dialect = "func", traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove))]
pub struct FuncOp {
    pub sym_name: String,
    #[attr]
    pub function_type: Type<'static>,
    pub sym_visibility: Option<String>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    #[attr]
    pub no_inline: bool,
    pub body: RegionId,
}

/// 每个参数 / 结果的属性字典：全为空时为 `None`，否则 `[{..}, {}, ..]`
fn per_value(dicts: Vec<Vec<NamedAttr<'static>>>) -> Option<Attribute<'static>> {
    if dicts.iter().all(Vec::is_empty) {
        return None;
    }
    Some(Attribute::Array(dicts.into_iter().map(Attribute::Dict).collect()))
}

/// `per_value` 的第 `i` 个字典（没有为空）
fn dict_at<'x>(a: &'x Option<Attribute<'static>>, i: usize) -> &'x [NamedAttr<'static>] {
    match a {
        Some(Attribute::Array(xs)) => match xs.get(i) {
            Some(Attribute::Dict(d)) => d,
            _ => &[],
        },
        _ => &[],
    }
}

/// ` {a = 1}`，空字典为空串
fn dict_text(d: &[NamedAttr<'_>]) -> String {
    if d.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = d.iter().map(|a| format!("{a}")).collect();
    format!(" {{{}}}", parts.join(", "))
}

impl<'a> IRParse<'a> for FuncOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut sym_visibility = None;
        for v in ["private", "public", "nested"] {
            if p.eat_kw(v) {
                sym_visibility = Some(String::from(v));
                break;
            }
        }
        p.ws();
        let sym_name = String::from(symbol_name(p.symbol()?));
        p.expect("(")?;
        let (mut named, mut inputs, mut in_attrs) = (Vec::new(), Vec::new(), Vec::new());
        if !p.eat(")") {
            loop {
                p.ws();
                if p.peek() == Some(b'%') {
                    let name = p.value_name()?;
                    p.expect(":")?;
                    let ty = p.ty()?;
                    let attrs = p.opt_dict()?;
                    let loc = p.opt_loc()?;
                    named.push((name, ty.clone(), loc));
                    inputs.push(ty.into_static());
                    in_attrs.push(attrs.into_iter().map(IntoStatic::into_static).collect());
                } else {
                    inputs.push(p.ty()?.into_static());
                    in_attrs.push(p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect());
                }
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
        }
        let (mut results, mut out_attrs) = (Vec::new(), Vec::new());
        if p.eat("->") {
            if p.eat("(") {
                if !p.eat(")") {
                    loop {
                        results.push(p.ty()?.into_static());
                        out_attrs.push(p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect());
                        if !p.eat(",") {
                            break;
                        }
                    }
                    p.expect(")")?;
                }
            } else {
                results.push(p.ty()?.into_static());
                out_attrs.push(Vec::new());
            }
        }
        let mut attrs: Vec<NamedAttr<'static>> = Vec::new();
        let mut no_inline = false;
        for a in p.opt_attributes()? {
            if &*a.name == "no_inline" {
                no_inline = true;
            } else {
                attrs.push(a.into_static());
            }
        }
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, named)? } else { p.empty_region(ssa) };
        Ok(FuncOp {
            sym_name,
            function_type: Type::Function(Box::new(FunctionType { inputs, results })),
            sym_visibility,
            arg_attrs: per_value(in_attrs),
            res_attrs: per_value(out_attrs),
            no_inline,
            body,
            attrs,
        })
    }
}

impl IRPrint for FuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (inputs, results) = match &self.function_type {
            Type::Function(f) => (&f.inputs[..], &f.results[..]),
            _ => (&[][..], &[][..]),
        };
        let mut out = String::from(" ");
        if let Some(v) = &self.sym_visibility {
            out.push_str(v);
            out.push(' ');
        }
        out.push_str(&symbol_text(&self.sym_name));
        let entry = ssa.blocks(self.body).first().copied();
        let args: Vec<String> = inputs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let d = dict_text(dict_at(&self.arg_attrs, i));
                match entry.and_then(|b| ssa.args(b).get(i).copied()) {
                    // 带函数体时参数属性按 region 参数打印：mlir-opt 不统计其中的别名
                    Some(v) => format!("{}: {t}{}", p.value(v), p.unvisited(&d)),
                    None => format!("{t}{d}"),
                }
            })
            .collect();
        out.push_str(&format!("({})", args.join(", ")));
        let any_attrs = (0..results.len()).any(|i| !dict_at(&self.res_attrs, i).is_empty());
        match results {
            [] => {}
            [t] if !any_attrs && !matches!(t, Type::Function(_)) => out.push_str(&format!(" -> {t}")),
            ts => {
                let parts: Vec<String> = ts.iter().enumerate().map(|(i, t)| format!("{t}{}", dict_text(dict_at(&self.res_attrs, i)))).collect();
                out.push_str(&format!(" -> ({})", parts.join(", ")));
            }
        }
        let mut attrs = self.attrs.clone();
        if self.no_inline {
            attrs.push(named("no_inline", Attribute::Unit));
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
        }
        out.push_str(&p.attributes(&attrs, &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

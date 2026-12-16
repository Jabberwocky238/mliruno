use super::*;

/// `linalg.generic {indexing_maps = [..], iterator_types = ["parallel", ..], ..} ins(..) outs(..) [attrs =  {..}] { body } [-> t]`
///
/// `iterator_types` 在 custom 形式里写成字符串，通用格式里是 `#linalg.iterator_type<..>`；
/// 函数体入口参数名为 `%in` / `%out`（MLIR 的 `getAsmBlockArgumentNames`）。
#[mlir::op(
    "linalg.generic",
    traits(HasRecursiveMemoryEffects, Reads(inputs), Writes(inputs), Reads(outputs), Writes(outputs))
)]
pub struct Generic {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Attribute<'static>,
    pub iterator_types: Attribute<'static>,
    pub doc: Option<Attribute<'static>>,
    pub library_call: Option<Attribute<'static>>,
    pub region: RegionId,
    pub result_tensors: Vec<Type<'static>>,
}

/// `[#linalg.iterator_type<parallel>, ..]` 的名字（`parallel`、`reduction`）
pub(super) fn iterator_names(types: &Attribute<'_>) -> Option<Vec<String>> {
    let Attribute::Array(xs) = types else { return None };
    xs.iter()
        .map(|x| match x {
            Attribute::Extended { ext, .. } if &*ext.name == "linalg.iterator_type" => ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>')).map(String::from),
            _ => None,
        })
        .collect()
}

/// `["parallel", ..]` 转成 `[#linalg.iterator_type<parallel>, ..]`
pub(super) fn iterator_types(names: &Attribute<'_>) -> Option<Attribute<'static>> {
    let Attribute::Array(xs) = names else { return None };
    let types = xs.iter().map(|x| match x {
        Attribute::Str { lit, ty: None } => Some(Attribute::Extended { ext: Box::new(Extended { name: Str::from("linalg.iterator_type"), body: Some(Str::from(format!("<{lit}>"))), params: Vec::new() }), ty: None }),
        _ => None,
    });
    types.collect::<Option<_>>().map(Attribute::Array)
}

impl<'a> IRParse<'a> for Generic {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut g = Generic::default();
        let (mut maps, mut iters) = (None, None);
        // 开头的字典（也可以是别名，读入时已展开）
        let head = match p.attr()? {
            Attribute::Dict(d) => d,
            _ => return p.err("linalg.generic: expected a dictionary"),
        };
        for a in head {
            match (&*a.name, a.value) {
                ("indexing_maps", Some(v)) => maps = Some(v.into_static()),
                ("iterator_types", Some(v)) => iters = iterator_types(&v),
                ("doc", Some(v)) => g.doc = Some(v.into_static()),
                ("library_call", Some(v)) => g.library_call = Some(v.into_static()),
                (name, value) => g.attrs.push(NamedAttr { name: Str::from(String::from(name)), value: value.map(IntoStatic::into_static) }),
            }
        }
        let (Some(maps), Some(iters)) = (maps, iters) else {
            return p.err("linalg.generic: needs indexing_maps and iterator_types (strings)");
        };
        (g.indexing_maps, g.iterator_types) = (maps, iters);
        g.attrs.extend(p.opt_dict()?.into_iter().map(IntoStatic::into_static));
        (g.inputs, _, g.outputs, _) = parse_ins_outs(p, ssa)?;
        if p.eat_kw("attrs") {
            p.expect("=")?;
            g.attrs.extend(p.opt_dict()?.into_iter().map(IntoStatic::into_static));
        }
        g.region = p.region(ctx, ssa)?;
        if p.eat("->") {
            g.result_tensors = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        Ok(g)
    }
}

impl IRPrint for Generic {
    const ARG_NAMES: Option<crate::ArgNamesFn<Self>> = Some(Self::arg_names);

    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" {");
        if let Some(d) = &self.doc {
            out.push_str(&format!("doc = {d}, "));
        }
        let names = iterator_names(&self.iterator_types).unwrap_or_default();
        let names: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
        out.push_str(&format!("indexing_maps = {}, iterator_types = [{}]", self.indexing_maps, names.join(", ")));
        if let Some(l) = &self.library_call {
            out.push_str(&format!(", library_call = {l}"));
        }
        out.push('}');
        out.push_str(&print_named(p, ssa, None, &[], &[], &self.inputs, &self.outputs, &[]));
        let d = p.attr_dict(&self.attrs, &[]);
        if !d.is_empty() {
            out.push_str(&format!(" attrs = {d}"));
        }
        if !ssa.region(self.region).blocks().is_empty() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.region, true));
        }
        match &self.result_tensors[..] {
            [] => {}
            [t] => out.push_str(&format!(" -> {t}")),
            ts => out.push_str(&format!(" -> ({})", mlircontext::Type::join(ts))),
        }
        out
    }
}

impl Generic {
    fn arg_names(&self, ssa: &SsaCfg<'_>, _: usize) -> Vec<Option<String>> {
        let args = ssa.region(self.region).blocks().first().map_or(0, |b| ssa.block(*b).args().len());
        (0..args).map(|i| Some(String::from(if i < self.inputs.len() { "in" } else { "out" }))).collect()
    }
}

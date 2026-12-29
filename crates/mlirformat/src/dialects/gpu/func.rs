use super::*;

use mlircontext::TypeData;

/// `gpu.func @name(%arg0: t, ..) [-> ..] [workgroup(%a : t, ..)] [private(%b : t, ..)] [kernel] [attributes {..}] { .. }`
///
/// `sym_name` 是可丢弃属性；workgroup / private 附属内存是入口块里排在参数之后的块参数。
#[mlir::op(
    "gpu.func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove, DictArrayAttr(arg_attrs, res_attrs, workgroup_attrib_attrs, private_attrib_attrs))
)]
pub struct Func {
    #[attr]
    pub function_type: Ty,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub workgroup_attrib_attrs: Option<Attribute<'static>>,
    pub private_attrib_attrs: Option<Attribute<'static>>,
    pub known_block_size: Option<Attribute<'static>>,
    pub known_grid_size: Option<Attribute<'static>>,
    pub known_cluster_size: Option<Attribute<'static>>,
    pub workgroup_attributions: Option<Attribute<'static>>,
    pub kernel: bool,
    pub body: RegionId,
}

/// custom 形式里写进 `attributes {..}` 的 properties
const KNOWN: [&str; 3] = ["known_block_size", "known_cluster_size", "known_grid_size"];

/// `workgroup(%a : t {attrs}, ..)` / `private(..)`：没有该关键字时为空
fn parse_attributions<'a>(p: &mut Cursor<'_, 'a>, kw: &str) -> Result<(Vec<EntryArg<'a>>, Vec<Vec<NamedAttr<'static>>>), ParseError> {
    let (mut args, mut dicts) = (Vec::new(), Vec::new());
    if !p.eat_kw(kw) {
        return Ok((args, dicts));
    }
    p.expect("(")?;
    if !p.eat(")") {
        loop {
            let name = p.value_name()?;
            p.expect(":")?;
            let ty = p.ty()?;
            dicts.push(p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect());
            let loc = p.opt_loc()?;
            args.push((name, ty, loc));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
    }
    Ok((args, dicts))
}

fn print_attributions(p: &Printer<'_>, ssa: &SsaCfg<'_>, kw: &str, args: &[ValueId], dicts: &Option<Attribute<'static>>) -> String {
    if args.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = args.iter().enumerate().map(|(i, v)| format!("{} : {}{}", p.value(*v), ssa.value(*v).ty(), dict_text(dict_at(dicts, i)))).collect();
    format!(" {kw}({})", parts.join(", "))
}

impl<'a> IRParse<'a> for Func {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        let args = parse_args(p)?;
        let (results, res_dicts) = parse_results(p)?;
        let (workgroup, workgroup_dicts) = parse_attributions(p, "workgroup")?;
        let (private, private_dicts) = parse_attributions(p, "private")?;
        let kernel = p.eat_kw("kernel");
        let mut f = Func { kernel, ..Default::default() };
        for a in p.opt_attributes()? {
            let v = a.value.clone().map(IntoStatic::into_static);
            match &*a.name {
                "known_block_size" => f.known_block_size = v,
                "known_grid_size" => f.known_grid_size = v,
                "known_cluster_size" => f.known_cluster_size = v,
                _ => f.attrs.push(a.into_static()),
            }
        }
        f.attrs.push(mlircontext::NamedAttr::of("sym_name", Attribute::Str { lit: Str::from(sym_name), ty: None }));
        f.attrs.sort_by(|a, b| a.name.cmp(&b.name));
        let count = workgroup.len();
        let mut entry = args.named;
        entry.extend(workgroup);
        entry.extend(private);
        f.body = p.region_with_entry(ctx, ssa, entry)?;
        f.function_type = ssa.interners().ty(TypeData::Function { inputs: args.types.into(), results: results.into() });
        f.arg_attrs = per_value(args.attrs);
        f.res_attrs = per_value(res_dicts);
        f.workgroup_attrib_attrs = per_value(workgroup_dicts);
        f.private_attrib_attrs = per_value(private_dicts);
        f.workgroup_attributions = (count != 0).then(|| Attribute::of_int(count as i128, Type::int(64)));
        Ok(f)
    }
}

impl IRPrint for Func {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (inputs, results) = match ssa.interners().ty_data(self.function_type) {
            TypeData::Function { inputs, results } => (&inputs[..], &results[..]),
            _ => (&[][..], &[][..]),
        };
        let name = match self.attrs.iter().find(|a| &*a.name == "sym_name").and_then(|a| a.value.as_ref()) {
            Some(Attribute::Str { lit, .. }) => String::from(&**lit),
            _ => String::new(),
        };
        let entry = ssa.region(self.body).blocks().first().copied();
        let mut out = format!(" {}", crate::Printer::symbol_text(&name));
        out.push_str(&print_args(p, ssa, entry, inputs, &self.arg_attrs));
        out.push_str(&print_results(ssa.interners(), results, &self.res_attrs));
        let extra: Vec<ValueId> = entry.map(|b| ssa.block(b).args().iter().skip(inputs.len()).copied().collect()).unwrap_or_default();
        let workgroups = match &self.workgroup_attributions {
            Some(a @ Attribute::Int { .. }) => a.as_i64().and_then(|v| v.try_into().ok()).unwrap_or(0),
            _ => 0,
        };
        let (workgroup, private) = extra.split_at(workgroups.min(extra.len()));
        out.push_str(&print_attributions(p, ssa, "workgroup", workgroup, &self.workgroup_attrib_attrs));
        out.push_str(&print_attributions(p, ssa, "private", private, &self.private_attrib_attrs));
        if self.kernel {
            out.push_str(" kernel");
        }
        let mut attrs: Vec<NamedAttr<'static>> = self.attrs.iter().filter(|a| &*a.name != "sym_name").cloned().collect();
        for (k, v) in KNOWN.iter().zip([&self.known_block_size, &self.known_cluster_size, &self.known_grid_size]) {
            if let Some(v) = v {
                attrs.push(mlircontext::NamedAttr::of(k, v.clone()));
            }
        }
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        out.push_str(&p.attributes(&attrs, &[]));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out
    }
}

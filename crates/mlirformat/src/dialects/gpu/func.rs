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
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub workgroup_attrib_attrs: Option<Attr>,
    pub private_attrib_attrs: Option<Attr>,
    pub known_block_size: Option<Attr>,
    pub known_grid_size: Option<Attr>,
    pub known_cluster_size: Option<Attr>,
    pub workgroup_attributions: Option<Attr>,
    pub kernel: bool,
    pub body: RegionId,
}

/// custom 形式里写进 `attributes {..}` 的 properties
const KNOWN: [&str; 3] = ["known_block_size", "known_cluster_size", "known_grid_size"];

/// `workgroup(%a : t {attrs}, ..)` / `private(..)`：没有该关键字时为空
fn parse_attributions(p: &mut Cursor<'_, '_>, kw: &str) -> Result<(Vec<EntryArg>, Vec<Vec<(Sym, Attr)>>), ParseError> {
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
            dicts.push(p.opt_dict()?);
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

fn print_attributions(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, kw: &str, args: &[ValueId], dicts: &Option<Attr>) -> String {
    if args.is_empty() {
        return String::new();
    }
    let itn = ssa.cfg().interners();
    let parts: Vec<String> = args.iter().enumerate().map(|(i, v)| format!("{} : {}{}", p.value(*v), Printer::type_text(itn, ssa.value(*v).ty()), Args::dict_text(itn, Args::dict_at(itn, dicts, i)))).collect();
    format!(" {kw}({})", parts.join(", "))
}

impl<'a> IRParse<'a> for Func {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let itn = ssa.cfg().interners().clone();
        p.ws();
        let sym_name = Body::str_attr(&itn, &p.symbol_name()?);
        let args = Args::parse(p)?;
        let (results, res_dicts) = Args::parse_results(p)?;
        let (workgroup, workgroup_dicts) = parse_attributions(p, "workgroup")?;
        let (private, private_dicts) = parse_attributions(p, "private")?;
        let kernel = p.eat_kw("kernel");
        let mut f = Func { kernel, ..Default::default() };
        for (name, value) in p.opt_attributes()? {
            // 只写名字的算没给值
            let given = Some(value).filter(|v| *v != Attr::UNIT);
            match itn.sym_str(name) {
                "known_block_size" => f.known_block_size = given,
                "known_grid_size" => f.known_grid_size = given,
                "known_cluster_size" => f.known_cluster_size = given,
                _ => f.attrs.push((name, value)),
            }
        }
        f.attrs.push((itn.sym("sym_name"), sym_name));
        f.attrs.sort_by_key(|a| itn.sym_str(a.0));
        let count = workgroup.len();
        let mut entry = args.named;
        entry.extend(workgroup);
        entry.extend(private);
        f.body = p.region_with_entry(ctx, ssa, entry)?;
        f.function_type = itn.ty(TypeData::Function { inputs: args.types.into(), results: results.into() });
        f.arg_attrs = Args::per_value(&itn, args.attrs);
        f.res_attrs = Args::per_value(&itn, res_dicts);
        f.workgroup_attrib_attrs = Args::per_value(&itn, workgroup_dicts);
        f.private_attrib_attrs = Args::per_value(&itn, private_dicts);
        f.workgroup_attributions = (count != 0).then(|| Body::int_attr(&itn, count as i64, Ty::I64));
        Ok(f)
    }
}

impl IRPrint for Func {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let (inputs, results) = match itn.ty_data(self.function_type) {
            TypeData::Function { inputs, results } => (&inputs[..], &results[..]),
            _ => (&[][..], &[][..]),
        };
        let name = self.attrs.iter().find(|a| itn.sym_str(a.0) == "sym_name").and_then(|a| Body::str(itn, a.1)).unwrap_or("");
        let entry = ssa.region(self.body).blocks().first().copied();
        let mut out = format!(" {}", Printer::symbol_text(name));
        out.push_str(&Args::print(p, ssa, entry, inputs, &self.arg_attrs));
        out.push_str(&Args::print_results(itn, results, &self.res_attrs));
        let extra: Vec<ValueId> = entry.map(|b| ssa.block(b).args().iter().skip(inputs.len()).copied().collect()).unwrap_or_default();
        let workgroups = self.workgroup_attributions.and_then(|a| itn.attr_data(a).as_i64()).and_then(|v| usize::try_from(v).ok()).unwrap_or(0);
        let (workgroup, private) = extra.split_at(workgroups.min(extra.len()));
        out.push_str(&print_attributions(p, ssa, "workgroup", workgroup, &self.workgroup_attrib_attrs));
        out.push_str(&print_attributions(p, ssa, "private", private, &self.private_attrib_attrs));
        if self.kernel {
            out.push_str(" kernel");
        }
        let mut attrs: Vec<(Sym, Attr)> = self.attrs.iter().filter(|a| itn.sym_str(a.0) != "sym_name").copied().collect();
        for (k, v) in KNOWN.iter().zip([self.known_block_size, self.known_cluster_size, self.known_grid_size]) {
            attrs.extend(v.map(|v| (itn.sym(k), v)));
        }
        attrs.sort_by_key(|a| itn.sym_str(a.0));
        out.push_str(&p.attributes(itn, &attrs, &[]));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out
    }
}

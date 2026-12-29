use super::*;

/// `gpu.launch [async [..]] [clusters(..) in (..)] blocks(%bx, %by, %bz) in (%sx = %a, ..) threads(..) in (..)
///   [dynamic_shared_memory_size %s] [module(..)] [function(..)] [cooperative] [workgroup(..)] [private(..)] { .. } {attrs}`
///
/// 入口块参数依次是 block id、thread id、grid 大小、block 大小（有 clusters 时再加 cluster id、cluster 大小），然后是附属内存。
#[mlir::op(
    "gpu.launch",
    traits(AffineScope, AutomaticAllocationScope, HasRecursiveMemoryEffects, AllTypesMatch(grid_size_x, grid_size_y, grid_size_z, block_size_x, block_size_y, block_size_z, cluster_size_x, cluster_size_y, cluster_size_z))
)]
pub struct LaunchOp {
    #[name = "asyncDependencies"]
    pub async_dependencies: Vec<ValueId>,
    #[name = "gridSizeX"]
    #[dtype(is = index)]
    pub grid_size_x: ValueId,
    #[name = "gridSizeY"]
    pub grid_size_y: ValueId,
    #[name = "gridSizeZ"]
    pub grid_size_z: ValueId,
    #[name = "blockSizeX"]
    pub block_size_x: ValueId,
    #[name = "blockSizeY"]
    pub block_size_y: ValueId,
    #[name = "blockSizeZ"]
    pub block_size_z: ValueId,
    #[name = "clusterSizeX"]
    pub cluster_size_x: Vec<ValueId>,
    #[name = "clusterSizeY"]
    pub cluster_size_y: Vec<ValueId>,
    #[name = "clusterSizeZ"]
    pub cluster_size_z: Vec<ValueId>,
    #[name = "dynamicSharedMemorySize"]
    #[dtype(is = i32)]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    pub cooperative: bool,
    pub module: Option<Attr>,
    pub function: Option<Attr>,
    #[attr(int = "i64")]
    pub workgroup_attributions: Option<Attr>,
    pub body: RegionId,
    #[name = "asyncToken"]
    pub async_token: Option<Ty>,
}

/// `(%x, %y, %z) in (%sx = %a, %sy = %b, %sz = %c)`：入口块参数名（id、大小）与大小对应的 operand
fn parse_assignment(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<([Sym; 3], [Sym; 3], [ValueId; 3]), ParseError> {
    p.expect("(")?;
    let a = p.value_name()?;
    p.expect(",")?;
    let b = p.value_name()?;
    p.expect(",")?;
    let c = p.value_name()?;
    p.expect(")")?;
    p.expect_lit("in")?;
    p.expect("(")?;
    let mut sizes = Vec::new();
    let mut values = Vec::new();
    for k in 0..3 {
        if k > 0 {
            p.expect(",")?;
        }
        sizes.push(p.value_name()?);
        p.expect("=")?;
        let v = p.value(ssa)?;
        p.typed(ssa, v, Ty::INDEX);
        values.push(v);
    }
    p.expect(")")?;
    let [x, y, z]: [Sym; 3] = sizes.try_into().map_err(|_| ParseError::new(p.pos(), "expected 3 sizes"))?;
    Ok(([a, b, c], [x, y, z], [values[0], values[1], values[2]]))
}

/// `(%x, %y, %z) in (%sx = %a, ..)`
fn print_assignment(p: &Printer<'_>, ids: &[ValueId], sizes: &[ValueId], operands: [ValueId; 3]) -> String {
    let pairs: Vec<String> = (0..3).map(|i| format!("{} = {}", p.value(sizes[i]), p.value(operands[i]))).collect();
    format!("({}, {}, {}) in ({})", p.value(ids[0]), p.value(ids[1]), p.value(ids[2]), pairs.join(", "))
}

/// `workgroup(%a : t, ..)` / `private(..)`
fn parse_attributions(p: &mut Cursor<'_, '_>, kw: &str) -> Result<Vec<EntryArg>, ParseError> {
    let mut args = Vec::new();
    if !p.eat_kw(kw) {
        return Ok(args);
    }
    p.expect("(")?;
    if !p.eat(")") {
        loop {
            let name = p.value_name()?;
            p.expect(":")?;
            let ty = p.ty()?;
            let loc = p.opt_loc()?;
            args.push((name, ty, loc));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
    }
    Ok(args)
}

fn print_attributions(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, kw: &str, args: &[ValueId]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = args.iter().map(|v| format!("{} : {}", p.value(*v), Printer::type_text(ssa.cfg().interners(), ssa.value(*v).ty()))).collect();
    format!(" {kw}({})", parts.join(", "))
}

/// `module(..)` / `function(..)`
fn parse_wrapped(p: &mut Cursor<'_, '_>, kw: &str) -> Result<Option<Attr>, ParseError> {
    if !p.eat_kw(kw) {
        return Ok(None);
    }
    p.expect("(")?;
    let a = p.attr()?;
    p.expect(")")?;
    Ok(Some(a))
}

impl<'a> IRParse<'a> for LaunchOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let token = crate::Cursor::fixed_type(ssa.cfg().interners(), "!gpu.async.token");
        let mut f = LaunchOp::default();
        if p.eat_kw("async") {
            f.async_token = Some(token);
            if p.eat("[") {
                f.async_dependencies = p.list("]", |p| p.value(ssa))?;
            }
        }
        for v in &f.async_dependencies {
            p.typed(ssa, *v, token);
        }
        let clusters = if p.eat_kw("clusters") { Some(parse_assignment(p, ssa)?) } else { None };
        p.expect_lit("blocks")?;
        let (block_ids, grid_names, grid) = parse_assignment(p, ssa)?;
        p.expect_lit("threads")?;
        let (thread_ids, block_names, block) = parse_assignment(p, ssa)?;
        [f.grid_size_x, f.grid_size_y, f.grid_size_z] = grid;
        [f.block_size_x, f.block_size_y, f.block_size_z] = block;
        if p.eat_kw("dynamic_shared_memory_size") {
            let s = p.value(ssa)?;
            p.typed(ssa, s, Ty::I32);
            f.dynamic_shared_memory_size.push(s);
        }
        f.module = parse_wrapped(p, "module")?;
        f.function = parse_wrapped(p, "function")?;
        f.cooperative = p.eat_kw("cooperative");
        let mut names: Vec<Sym> = Vec::new();
        names.extend(block_ids);
        names.extend(thread_ids);
        names.extend(grid_names);
        names.extend(block_names);
        if let Some((ids, sizes, [x, y, z])) = clusters {
            names.extend(ids);
            names.extend(sizes);
            (f.cluster_size_x, f.cluster_size_y, f.cluster_size_z) = (vec![x], vec![y], vec![z]);
        }
        let mut args: Vec<EntryArg> = names.into_iter().map(|n| (n, Ty::INDEX, None)).collect();
        let workgroup = parse_attributions(p, "workgroup")?;
        let private = parse_attributions(p, "private")?;
        f.workgroup_attributions = (!workgroup.is_empty()).then(|| Body::int_attr(ssa.cfg().interners(), workgroup.len() as i64, Ty::I64));
        args.extend(workgroup);
        args.extend(private);
        f.body = p.region_with_entry(ctx, ssa, args)?;
        f.attrs = p.opt_dict()?;
        Ok(f)
    }
}

impl IRPrint for LaunchOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let cluster = self.cluster_size_x.len() == 1 && self.cluster_size_y.len() == 1 && self.cluster_size_z.len() == 1;
        let config = if cluster { 18 } else { 12 };
        let args: Vec<ValueId> = ssa.region(self.body).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let mut out = String::new();
        if !self.async_token.is_none() {
            out.push_str(" async");
            if !self.async_dependencies.is_empty() {
                out.push_str(&format!(" [{}]", p.values(&self.async_dependencies)));
            }
        }
        if args.len() < config {
            return out;
        }
        if cluster {
            out.push_str(" clusters");
            out.push_str(&print_assignment(p, &args[12..15], &args[15..18], [self.cluster_size_x[0], self.cluster_size_y[0], self.cluster_size_z[0]]));
        }
        out.push_str(" blocks");
        out.push_str(&print_assignment(p, &args[0..3], &args[6..9], [self.grid_size_x, self.grid_size_y, self.grid_size_z]));
        out.push_str(" threads");
        out.push_str(&print_assignment(p, &args[3..6], &args[9..12], [self.block_size_x, self.block_size_y, self.block_size_z]));
        if let Some(s) = self.dynamic_shared_memory_size.first() {
            out.push_str(&format!(" dynamic_shared_memory_size {}", p.value(*s)));
        }
        if let Some(m) = self.module {
            out.push_str(&format!(" module({})", Printer::attr_text(ssa.cfg().interners(), m)));
        }
        if let Some(f) = self.function {
            out.push_str(&format!(" function({})", Printer::attr_text(ssa.cfg().interners(), f)));
        }
        if self.cooperative {
            out.push_str(" cooperative");
        }
        let workgroups = self.workgroup_attributions.and_then(|a| ssa.cfg().interners().attr_data(a).as_i64()).and_then(|v| usize::try_from(v).ok()).unwrap_or(0);
        let extra = &args[config..];
        let (workgroup, private) = extra.split_at(workgroups.min(extra.len()));
        out.push_str(&print_attributions(p, ssa, "workgroup", workgroup));
        out.push_str(&print_attributions(p, ssa, "private", private));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}

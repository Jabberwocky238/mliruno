use super::*;

/// `gpu.launch [async [..]] [clusters(..) in (..)] blocks(%bx, %by, %bz) in (%sx = %a, ..) threads(..) in (..)
///   [dynamic_shared_memory_size %s] [module(..)] [function(..)] [cooperative] [workgroup(..)] [private(..)] { .. } {attrs}`
///
/// 入口块参数依次是 block id、thread id、grid 大小、block 大小（有 clusters 时再加 cluster id、cluster 大小），然后是附属内存。
#[mlir::op(
    "gpu.launch",
    results(async_token),
    traits(AffineScope, AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects)
)]
pub struct LaunchOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(index_ty, name = "gridSizeX")]
    pub grid_size_x: ValueId,
    #[slot(index_ty, name = "gridSizeY")]
    pub grid_size_y: ValueId,
    #[slot(index_ty, name = "gridSizeZ")]
    pub grid_size_z: ValueId,
    #[slot(index_ty, name = "blockSizeX")]
    pub block_size_x: ValueId,
    #[slot(index_ty, name = "blockSizeY")]
    pub block_size_y: ValueId,
    #[slot(index_ty, name = "blockSizeZ")]
    pub block_size_z: ValueId,
    #[slot(index_ty, name = "clusterSizeX")]
    pub cluster_size_x: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeY")]
    pub cluster_size_y: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeZ")]
    pub cluster_size_z: Vec<ValueId>,
    #[slot(i32_ty, name = "dynamicSharedMemorySize")]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    pub cooperative: bool,
    pub module: Option<Attribute<'static>>,
    pub function: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub workgroup_attributions: Option<Attribute<'static>>,
    pub body: RegionId,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'static>>,
    #[dtype(name = "index_ty", is = index)]
    pub index_ty: Type<'static>,
    #[dtype(name = "i32_ty", is = i32)]
    pub i32_ty: Type<'static>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'static>>,
}

/// `(%x, %y, %z) in (%sx = %a, %sy = %b, %sz = %c)`：入口块参数名（id、大小）与大小对应的 operand
#[allow(clippy::type_complexity)]
fn parse_assignment<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<([Str<'a>; 3], [Str<'a>; 3], [ValueId; 3]), ParseError> {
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
        p.typed(ssa, v, Type::Index);
        values.push(v);
    }
    p.expect(")")?;
    let [x, y, z]: [Str<'a>; 3] = sizes.try_into().map_err(|_| ParseError::new(p.pos(), "expected 3 sizes"))?;
    Ok(([a, b, c], [x, y, z], [values[0], values[1], values[2]]))
}

/// `(%x, %y, %z) in (%sx = %a, ..)`
fn print_assignment(p: &Printer<'_>, ids: &[ValueId], sizes: &[ValueId], operands: [ValueId; 3]) -> String {
    let pairs: Vec<String> = (0..3).map(|i| format!("{} = {}", p.value(sizes[i]), p.value(operands[i]))).collect();
    format!("({}, {}, {}) in ({})", p.value(ids[0]), p.value(ids[1]), p.value(ids[2]), pairs.join(", "))
}

/// `workgroup(%a : t, ..)` / `private(..)`
fn parse_attributions<'a>(p: &mut Cursor<'_, 'a>, kw: &str) -> Result<Vec<(Str<'a>, Type<'a>, Option<Str<'a>>)>, ParseError> {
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

fn print_attributions(p: &Printer<'_>, ssa: &SsaCfg<'_>, kw: &str, args: &[ValueId]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = args.iter().map(|v| format!("{} : {}", p.value(*v), ssa.value_type(*v))).collect();
    format!(" {kw}({})", parts.join(", "))
}

/// `module(..)` / `function(..)`
fn parse_wrapped(p: &mut Cursor<'_, '_>, kw: &str) -> Result<Option<Attribute<'static>>, ParseError> {
    if !p.eat_kw(kw) {
        return Ok(None);
    }
    p.expect("(")?;
    let a = p.attr()?.into_static();
    p.expect(")")?;
    Ok(Some(a))
}

impl<'a> IRParse<'a> for LaunchOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let token = fixed_type("!gpu.async.token");
        let mut f = LaunchOp { index_ty: Type::Index, i32_ty: Type::int(32), ..Default::default() };
        if p.eat_kw("async") {
            f.async_token.push(token.clone());
            if p.eat("[") {
                f.async_dependencies = p.list("]", |p| p.value(ssa))?;
            }
        }
        for v in &f.async_dependencies {
            p.typed(ssa, *v, token.clone());
        }
        f.async_dependencies_ty = vec![token; f.async_dependencies.len()];
        let clusters = if p.eat_kw("clusters") { Some(parse_assignment(p, ssa)?) } else { None };
        p.expect_lit("blocks")?;
        let (block_ids, grid_names, grid) = parse_assignment(p, ssa)?;
        p.expect_lit("threads")?;
        let (thread_ids, block_names, block) = parse_assignment(p, ssa)?;
        [f.grid_size_x, f.grid_size_y, f.grid_size_z] = grid;
        [f.block_size_x, f.block_size_y, f.block_size_z] = block;
        if p.eat_kw("dynamic_shared_memory_size") {
            let s = p.value(ssa)?;
            p.typed(ssa, s, Type::int(32));
            f.dynamic_shared_memory_size.push(s);
        }
        f.module = parse_wrapped(p, "module")?;
        f.function = parse_wrapped(p, "function")?;
        f.cooperative = p.eat_kw("cooperative");
        let mut names: Vec<Str<'a>> = Vec::new();
        names.extend(block_ids);
        names.extend(thread_ids);
        names.extend(grid_names);
        names.extend(block_names);
        if let Some((ids, sizes, [x, y, z])) = clusters {
            names.extend(ids);
            names.extend(sizes);
            (f.cluster_size_x, f.cluster_size_y, f.cluster_size_z) = (vec![x], vec![y], vec![z]);
        }
        let mut args: Vec<(Str<'a>, Type<'a>, Option<Str<'a>>)> = names.into_iter().map(|n| (n, Type::Index, None)).collect();
        let workgroup = parse_attributions(p, "workgroup")?;
        let private = parse_attributions(p, "private")?;
        f.workgroup_attributions = (!workgroup.is_empty()).then(|| Attribute::Int { lit: Str::from(format!("{}", workgroup.len())), ty: Some(Type::int(64)) });
        args.extend(workgroup);
        args.extend(private);
        f.body = p.region_with_entry(ctx, ssa, args)?;
        f.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(f)
    }
}

impl IRPrint for LaunchOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let cluster = self.cluster_size_x.len() == 1 && self.cluster_size_y.len() == 1 && self.cluster_size_z.len() == 1;
        let config = if cluster { 18 } else { 12 };
        let args: Vec<ValueId> = ssa.blocks(self.body).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let mut out = String::new();
        if !self.async_token.is_empty() {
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
        if let Some(m) = &self.module {
            out.push_str(&format!(" module({m})"));
        }
        if let Some(f) = &self.function {
            out.push_str(&format!(" function({f})"));
        }
        if self.cooperative {
            out.push_str(" cooperative");
        }
        let workgroups = match &self.workgroup_attributions {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse().unwrap_or(0),
            _ => 0,
        };
        let extra = &args[config..];
        let (workgroup, private) = extra.split_at(workgroups.min(extra.len()));
        out.push_str(&print_attributions(p, ssa, "workgroup", workgroup));
        out.push_str(&print_attributions(p, ssa, "private", private));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}

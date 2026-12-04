#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("gpu.launch", custom, results(async_token), traits(AffineScope, AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), ods("cooperative" = C::Unit, "module" = C::FlatSymbolRef, "function" = C::FlatSymbolRef, "workgroup_attributions" = C::Int { width: 64, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct LaunchOp<'a> {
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
    pub module: Option<Attribute<'a>>,
    pub function: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub workgroup_attributions: Option<Attribute<'a>>,
    pub body: RegionId,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'a>>,
    #[dtype(name = "index_ty", is = index)]
    pub index_ty: Type<'a>,
    #[dtype(name = "i32_ty", is = i32)]
    pub i32_ty: Type<'a>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'a>>,
}

impl<'a> LaunchOp<'a> {
    /// `(%x, %y, %z) in (%sx = %a, %sy = %b, %sz = %c)`: the ids and sizes of the body's entry
    /// block, and the sizes they are
    pub(super) fn assignment(p: &mut Printer<'_, '_>, ids: &[BlockArg<'_>], sizes: &[BlockArg<'_>], operands: [ValueId; 3]) -> fmt::Result {
        let v = p.ids();
        write!(p, "({}, {}, {}) in (", v.v(ids[0].value), v.v(ids[1].value), v.v(ids[2].value))?;
        for i in 0..3 {
            write!(p, "{}{} = {}", if i > 0 { ", " } else { "" }, v.v(sizes[i].value), v.v(operands[i]))?;
        }
        p.write_char(')')
    }

    pub(super) fn parse_assignment(p: &mut Parser<'a, '_>) -> R<([&'a str; 3], [&'a str; 3], [ValueId; 3])> {
        p.expect("(")?;
        let a = p.sigil('%')?;
        p.expect(",")?;
        let b = p.sigil('%')?;
        p.expect(",")?;
        let c = p.sigil('%')?;
        p.expect(")")?;
        p.expect_lit("in")?;
        p.expect("(")?;
        let one = |p: &mut Parser<'a, '_>, first: bool| -> R<(&'a str, ValueId)> {
            if !first {
                p.expect(",")?;
            }
            let size = p.sigil('%')?;
            p.expect("=")?;
            Ok((size, p.value()?))
        };
        let (x, y, z) = (one(p, true)?, one(p, false)?, one(p, false)?);
        p.expect(")")?;
        Ok(([a, b, c], [x.0, y.0, z.0], [x.1, y.1, z.1]))
    }

    pub(super) fn workgroups(&self) -> Option<usize> {
        match &self.workgroup_attributions {
            None => Some(0),
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            Some(_) => None,
        }
    }
}

impl Print for LaunchOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let clusters = [&self.cluster_size_x, &self.cluster_size_y, &self.cluster_size_z];
        let cluster = clusters.iter().all(|c| c.len() == 1);
        let config = if cluster { 18 } else { 12 };
        let args = p.entry_args(self.body).unwrap_or_default();
        let regular = (cluster || clusters.iter().all(|c| c.is_empty()))
            && self.dynamic_shared_memory_size.len() <= 1
            && (!self.async_token.is_empty() || self.async_dependencies.is_empty())
            && self.workgroups().is_some_and(|w| args.len() >= config + w)
            && args[..config.min(args.len())].iter().all(|a| a.ty == Type::Index);
        if !regular {
            return self.print_generic(p);
        }
        let workgroups = self.workgroups().unwrap_or(0);
        p.op_name(Self::spec().name)?;
        if !self.async_token.is_empty() {
            p.write_str(" async")?;
            if !self.async_dependencies.is_empty() {
                let v = p.ids();
                write!(p, " [{}]", v.vs(&self.async_dependencies, ", "))?;
            }
        }
        if cluster {
            p.write_str(" clusters")?;
            Self::assignment(p, &args[12..15], &args[15..18], [self.cluster_size_x[0], self.cluster_size_y[0], self.cluster_size_z[0]])?;
        }
        p.write_str(" blocks")?;
        Self::assignment(p, &args[0..3], &args[6..9], [self.grid_size_x, self.grid_size_y, self.grid_size_z])?;
        p.write_str(" threads")?;
        Self::assignment(p, &args[3..6], &args[9..12], [self.block_size_x, self.block_size_y, self.block_size_z])?;
        if let [s] = self.dynamic_shared_memory_size.as_slice() {
            let v = p.ids();
            write!(p, " dynamic_shared_memory_size {}", v.v(*s))?;
        }
        if let Some(m) = &self.module {
            write!(p, " module({m})")?;
        }
        if let Some(f) = &self.function {
            write!(p, " function({f})")?;
        }
        if self.cooperative {
            p.write_str(" cooperative")?;
        }
        let (workgroup, private) = args[config..].split_at(workgroups);
        Func::attributions(p, "workgroup", workgroup, &None)?;
        Func::attributions(p, "private", private, &None)?;
        p.write_char(' ')?;
        p.region(self.body, false)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for LaunchOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let async_token = if p.eat_kw("async") { vec![LaunchFunc::token()] } else { Vec::new() };
        let async_dependencies = if !async_token.is_empty() && p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
        let clusters = if p.eat_kw("clusters") { Some(LaunchOp::parse_assignment(p)?) } else { None };
        p.expect_lit("blocks")?;
        let (block_ids, grid_names, grid) = LaunchOp::parse_assignment(p)?;
        p.expect_lit("threads")?;
        let (thread_ids, block_names, block) = LaunchOp::parse_assignment(p)?;
        let dynamic_shared_memory_size = if p.eat_kw("dynamic_shared_memory_size") { vec![p.value()?] } else { Vec::new() };
        let module = if p.eat_kw("module") {
            p.expect("(")?;
            let a = p.attr()?;
            p.expect(")")?;
            Some(a)
        } else {
            None
        };
        let function = if p.eat_kw("function") {
            p.expect("(")?;
            let a = p.attr()?;
            p.expect(")")?;
            Some(a)
        } else {
            None
        };
        let cooperative = p.eat_kw("cooperative");
        let mut names: Vec<&str> = Vec::new();
        names.extend(block_ids);
        names.extend(thread_ids);
        names.extend(grid_names);
        names.extend(block_names);
        if let Some((ids, sizes, _)) = &clusters {
            names.extend(ids);
            names.extend(sizes);
        }
        let mut args: Vec<BlockArg<'_>> = names.into_iter().map(|n| p.new_arg(n, Type::Index, None)).collect();
        let (workgroup, _) = Func::parse_attributions(p, "workgroup")?;
        let (private, _) = Func::parse_attributions(p, "private")?;
        let workgroup_attributions = (!workgroup.is_empty()).then(|| Attribute::Int { lit: Str::Owned(alloc::format!("{}", workgroup.len())), ty: Some(Type::int(64)) });
        args.extend(workgroup);
        args.extend(private);
        let body = p.region()?;
        p.set_entry(body, args);
        let attrs = p.opt_dict()?;
        let [cluster_size_x, cluster_size_y, cluster_size_z] = clusters.map_or_else(|| [Vec::new(), Vec::new(), Vec::new()], |(_, _, c)| c.map(|v| vec![v]));
        let op = LaunchOp {
            async_dependencies_ty: vec![LaunchFunc::token(); async_dependencies.len()],
            async_dependencies,
            grid_size_x: grid[0],
            grid_size_y: grid[1],
            grid_size_z: grid[2],
            block_size_x: block[0],
            block_size_y: block[1],
            block_size_z: block[2],
            cluster_size_x,
            cluster_size_y,
            cluster_size_z,
            dynamic_shared_memory_size,
            cooperative,
            module,
            function,
            workgroup_attributions,
            body,
            index_ty: Type::Index,
            i32_ty: Type::int(32),
            async_token,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

use crate::common::{Attribute, BlockArg, FunctionType, NamedAttr, Op, Parse, Print, Str, Type};
use crate::{RegionId, ValueId};
use crate::printer::Printer;
use crate::mlir;
use crate::parser::{Parser, R};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::{self, Write};

#[mlir::op("gpu.func", custom, traits(AffineScope, AutomaticAllocationScope, HasParent = [crate::dialects::gpu::GPUModuleOp], IsIsolatedFromAbove))]
pub struct Func<'a> {
    #[attr]
    pub function_type: Type<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub workgroup_attrib_attrs: Option<Attribute<'a>>,
    pub private_attrib_attrs: Option<Attribute<'a>>,
    pub known_block_size: Option<Attribute<'a>>,
    pub known_grid_size: Option<Attribute<'a>>,
    pub known_cluster_size: Option<Attribute<'a>>,
    pub workgroup_attributions: Option<Attribute<'a>>,
    pub kernel: bool,
    pub body: RegionId,
}

const HEAD: [&str; 2] = ["sym_name", "gpu.kernel"];

impl<'a> Func<'a> {
    #[inline]
    fn attr(&self, name: &str) -> Option<&Option<Attribute<'a>>> {
        self.attrs.iter().find(|a| a.name == name).map(|a| &a.value)
    }

    fn known(&self) -> [(&'static str, &Option<Attribute<'a>>); 3] {
        [("known_block_size", &self.known_block_size), ("known_cluster_size", &self.known_cluster_size), ("known_grid_size", &self.known_grid_size)]
    }

    fn workgroups(&self) -> Option<usize> {
        match &self.workgroup_attributions {
            None => Some(0),
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            Some(_) => None,
        }
    }

    fn attributions(p: &mut Printer<'_, '_>, keyword: &str, args: &[BlockArg<'_>], dicts: &Option<Attribute<'a>>) -> fmt::Result {
        if args.is_empty() {
            return Ok(());
        }
        write!(p, " {keyword}(")?;
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                p.write_str(", ")?;
            }
            p.value(a.value)?;
            write!(p, " : {}", a.ty)?;
            if let Some(d) = dicts.as_ref().and_then(|a| a.dict_at(i)) {
                write!(p, " {d}")?;
            }
        }
        p.write_char(')')
    }

    fn parse_attributions(p: &mut Parser<'a, '_>, keyword: &str) -> R<(Vec<BlockArg<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        if !p.eat_kw(keyword) {
            return Ok((Vec::new(), Vec::new()));
        }
        p.expect("(")?;
        let entries = p.list(")", |p| {
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            Ok((p.new_arg(name, ty, None), p.opt_dict()?))
        })?;
        Ok(entries.into_iter().unzip())
    }
}

impl Print for Func<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Type::Function(ty), Some(Some(Attribute::Str { lit: name, .. })), Some(workgroups)) = (&self.function_type, self.attr("sym_name"), self.workgroups()) else {
            return self.print_generic(p);
        };
        if workgroups == 0 && self.workgroup_attributions.is_some() {
            return self.print_generic(p);
        };
        let args = p.entry_args(self.body).unwrap_or_default();
        if args.len() < ty.inputs.len() + workgroups {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(name)?;
        p.func_signature(ty, &args[..ty.inputs.len()], self.arg_attrs.as_ref(), self.res_attrs.as_ref())?;
        let extra = &args[ty.inputs.len()..];
        let (workgroup, private) = extra.split_at(workgroups);
        Self::attributions(p, "workgroup", workgroup, &self.workgroup_attrib_attrs)?;
        Self::attributions(p, "private", private, &self.private_attrib_attrs)?;
        if self.kernel || self.attr("gpu.kernel").is_some() {
            p.write_str(" kernel")?;
        }
        let mut attrs = self.attrs.clone();
        for (name, a) in self.known() {
            if let Some(a) = a {
                attrs.push(NamedAttr { name: name.into(), value: Some(a.clone()) });
            }
        }
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("attributes ", &attrs, &HEAD)?;
        p.write_char(' ')?;
        p.region(self.body, false)?;
        p.loc(&self.loc)
    }
}

impl Parse for Func<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = p.sym_name()?;
        p.expect("(")?;
        let entries = p.list(")", |p| {
            let start = p.here();
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            let attrs = p.opt_dict()?;
            let loc = p.opt_loc()?;
            let loc = p.loc_or_file(loc, start);
            Ok((p.new_arg(name, ty.clone(), loc), ty, attrs))
        })?;
        let results = if !p.eat("->") {
            Vec::new()
        } else if p.eat("(") {
            p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?
        } else {
            vec![(p.ty()?, Vec::new())]
        };
        let (workgroup, workgroup_dicts) = Func::parse_attributions(p, "workgroup")?;
        let (private, private_dicts) = Func::parse_attributions(p, "private")?;
        let kernel = p.eat_kw("kernel");
        let mut attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let body = p.region()?;
        let (mut args, mut inputs, mut arg_dicts) = (Vec::new(), Vec::new(), Vec::new());
        for (arg, ty, d) in entries {
            args.push(arg);
            inputs.push(ty);
            arg_dicts.push(d);
        }
        attrs.push(NamedAttr { name: "sym_name".into(), value: Some(Attribute::Str { lit: Str::Owned(sym_name), ty: None }) });
        let workgroup_attributions = (!workgroup.is_empty()).then(|| Attribute::Int { lit: Str::Owned(alloc::format!("{}", workgroup.len())), ty: Some(Type::int(64)) });
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        let mut known = |name: &str| attrs.iter().position(|a| a.name == name).and_then(|i| attrs.remove(i).value);
        let (known_block_size, known_grid_size, known_cluster_size) = (known("known_block_size"), known("known_grid_size"), known("known_cluster_size"));
        args.extend(workgroup);
        args.extend(private);
        p.set_entry(body, args);
        let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let op = Func {
            function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results })),
            arg_attrs: Attribute::dicts(arg_dicts),
            res_attrs: Attribute::dicts(res_dicts),
            workgroup_attrib_attrs: Attribute::dicts(workgroup_dicts),
            private_attrib_attrs: Attribute::dicts(private_dicts),
            known_block_size,
            known_grid_size,
            known_cluster_size,
            workgroup_attributions,
            kernel,
            body,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

#[mlir::op("gpu.launch_func", custom, results(async_token), traits(AttrSizedOperandSegments))]
pub struct LaunchFunc<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(grid_size_x_ty, name = "gridSizeX")]
    pub grid_size_x: ValueId,
    #[slot(grid_size_x_ty, name = "gridSizeY")]
    pub grid_size_y: ValueId,
    #[slot(grid_size_x_ty, name = "gridSizeZ")]
    pub grid_size_z: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeX")]
    pub block_size_x: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeY")]
    pub block_size_y: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeZ")]
    pub block_size_z: ValueId,
    #[slot(cluster_size_x_ty, name = "clusterSizeX")]
    pub cluster_size_x: Vec<ValueId>,
    #[slot(cluster_size_y_ty, name = "clusterSizeY")]
    pub cluster_size_y: Vec<ValueId>,
    #[slot(cluster_size_z_ty, name = "clusterSizeZ")]
    pub cluster_size_z: Vec<ValueId>,
    #[slot(dynamic_shared_memory_size_ty, name = "dynamicSharedMemorySize")]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    #[slot(kernel_operands_ty, name = "kernelOperands")]
    pub kernel_operands: Vec<ValueId>,
    #[slot(async_object_ty, name = "asyncObject")]
    pub async_object: Vec<ValueId>,
    pub kernel: Attribute<'a>,
    pub cooperative: bool,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'a>>,
    #[dtype(name = "gridSizeX_ty")]
    pub grid_size_x_ty: Type<'a>,
    #[dtype(name = "clusterSizeX_ty")]
    pub cluster_size_x_ty: Vec<Type<'a>>,
    #[dtype(name = "clusterSizeY_ty")]
    pub cluster_size_y_ty: Vec<Type<'a>>,
    #[dtype(name = "clusterSizeZ_ty")]
    pub cluster_size_z_ty: Vec<Type<'a>>,
    #[dtype(name = "dynamicSharedMemorySize_ty", is = i32)]
    pub dynamic_shared_memory_size_ty: Type<'a>,
    #[dtype(name = "kernelOperands_ty")]
    pub kernel_operands_ty: Vec<Type<'a>>,
    #[dtype(name = "asyncObject_ty")]
    pub async_object_ty: Vec<Type<'a>>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'a>>,
}

impl<'a> LaunchFunc<'a> {
    #[inline]
    fn token() -> Type<'a> {
        Type::Extended(alloc::boxed::Box::new(crate::common::Extended { name: "gpu.async.token".into(), body: None, params: Vec::new() }))
    }

    fn triple(p: &mut Parser<'a, '_>) -> R<[ValueId; 3]> {
        p.expect("(")?;
        let x = p.value()?;
        p.expect(",")?;
        let y = p.value()?;
        p.expect(",")?;
        let z = p.value()?;
        p.expect(")")?;
        Ok([x, y, z])
    }
}

impl Print for LaunchFunc<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let clusters = [&self.cluster_size_x, &self.cluster_size_y, &self.cluster_size_z];
        let regular = clusters.iter().all(|c| c.len() == clusters[0].len() && c.len() <= 1)
            && self.async_object.len() <= 1
            && self.dynamic_shared_memory_size.len() <= 1
            && [&self.cluster_size_x_ty, &self.cluster_size_y_ty, &self.cluster_size_z_ty].iter().all(|t| t.iter().all(|t| *t == self.grid_size_x_ty));
        if !regular {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        if !self.async_token.is_empty() {
            p.write_str("async")?;
        }
        let ids = p.ids();
        if !self.async_dependencies.is_empty() {
            write!(p, "{}[{}]", if self.async_token.is_empty() { "" } else { " " }, ids.vs(&self.async_dependencies, ", "))?;
        }
        if let (Some(o), Some(t)) = (self.async_object.first(), self.async_object_ty.first()) {
            write!(p, "<{} : {t}>", ids.v(*o))?;
        }
        write!(p, " {}", self.kernel)?;
        if let [x] = self.cluster_size_x.as_slice() {
            write!(p, " clusters in ({}, {}, {})", ids.v(*x), ids.v(self.cluster_size_y[0]), ids.v(self.cluster_size_z[0]))?;
        }
        write!(p, " blocks in ({}, {}, {})", ids.v(self.grid_size_x), ids.v(self.grid_size_y), ids.v(self.grid_size_z))?;
        write!(p, " threads in ({}, {}, {})", ids.v(self.block_size_x), ids.v(self.block_size_y), ids.v(self.block_size_z))?;
        p.write_char(' ')?;
        if self.grid_size_x_ty != Type::Index {
            write!(p, ": {}", self.grid_size_x_ty)?;
        }
        if let [s] = self.dynamic_shared_memory_size.as_slice() {
            write!(p, " dynamic_shared_memory_size {}", ids.v(*s))?;
        }
        if self.cooperative {
            p.write_str(" cooperative")?;
        }
        p.write_char(' ')?;
        if !self.kernel_operands.is_empty() {
            p.write_str("args(")?;
            for (i, (v, t)) in self.kernel_operands.iter().zip(&self.kernel_operands_ty).enumerate() {
                write!(p, "{}{} : {t}", if i > 0 { ", " } else { "" }, ids.v(*v))?;
            }
            p.write_char(')')?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for LaunchFunc<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let async_token = if p.eat_kw("async") { vec![LaunchFunc::token()] } else { Vec::new() };
        let async_dependencies = if p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
        let (mut async_object, mut async_object_ty) = (Vec::new(), Vec::new());
        if p.eat("<") {
            async_object.push(p.value()?);
            p.expect(":")?;
            async_object_ty.push(p.ty()?);
            p.expect(">")?;
        }
        let kernel = p.attr()?;
        let clusters = if p.eat_kw("clusters") {
            p.expect_lit("in")?;
            Some(LaunchFunc::triple(p)?)
        } else {
            None
        };
        p.expect_lit("blocks")?;
        p.expect_lit("in")?;
        let [grid_size_x, grid_size_y, grid_size_z] = LaunchFunc::triple(p)?;
        p.expect_lit("threads")?;
        p.expect_lit("in")?;
        let [block_size_x, block_size_y, block_size_z] = LaunchFunc::triple(p)?;
        let grid_size_x_ty = if p.eat(":") { p.ty()? } else { Type::Index };
        let dynamic_shared_memory_size = if p.eat_kw("dynamic_shared_memory_size") { vec![p.value()?] } else { Vec::new() };
        let cooperative = p.eat_kw("cooperative");
        let (mut kernel_operands, mut kernel_operands_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("args") {
            p.expect("(")?;
            for (v, t) in p.list(")", |p| {
                let v = p.value()?;
                p.expect(":")?;
                Ok((v, p.ty()?))
            })? {
                kernel_operands.push(v);
                kernel_operands_ty.push(t);
            }
        }
        let attrs = p.opt_dict()?;
        let cluster_ty = if clusters.is_some() { vec![grid_size_x_ty.clone()] } else { Vec::new() };
        let [cluster_size_x, cluster_size_y, cluster_size_z] = clusters.map_or_else(|| [Vec::new(), Vec::new(), Vec::new()], |c| c.map(|v| vec![v]));
        let op = LaunchFunc {
            async_dependencies_ty: vec![LaunchFunc::token(); async_dependencies.len()],
            async_dependencies,
            grid_size_x,
            grid_size_y,
            grid_size_z,
            block_size_x,
            block_size_y,
            block_size_z,
            cluster_size_x,
            cluster_size_y,
            cluster_size_z,
            dynamic_shared_memory_size,
            kernel_operands,
            async_object,
            kernel,
            cooperative,
            grid_size_x_ty,
            cluster_size_x_ty: cluster_ty.clone(),
            cluster_size_y_ty: cluster_ty.clone(),
            cluster_size_z_ty: cluster_ty,
            dynamic_shared_memory_size_ty: Type::int(32),
            kernel_operands_ty,
            async_object_ty,
            async_token,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

#[mlir::op("gpu.launch", custom, results(async_token), traits(AffineScope, AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects))]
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
    fn assignment(p: &mut Printer<'_, '_>, ids: &[BlockArg<'_>], sizes: &[BlockArg<'_>], operands: [ValueId; 3]) -> fmt::Result {
        let v = p.ids();
        write!(p, "({}, {}, {}) in (", v.v(ids[0].value), v.v(ids[1].value), v.v(ids[2].value))?;
        for i in 0..3 {
            write!(p, "{}{} = {}", if i > 0 { ", " } else { "" }, v.v(sizes[i].value), v.v(operands[i]))?;
        }
        p.write_char(')')
    }

    fn parse_assignment(p: &mut Parser<'a, '_>) -> R<([&'a str; 3], [&'a str; 3], [ValueId; 3])> {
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

    fn workgroups(&self) -> Option<usize> {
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

/// `gpu.warp_execute_on_lane_0(%id)[32] args(%a : t) -> (types) { ^bb0(..): .. } {attrs}`: the
/// terminator left out where nothing is yielded
#[mlir::op("gpu.warp_execute_on_lane_0", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::gpu::YieldOp))]
pub struct WarpExecuteOnLane0Op<'a> {
    #[slot(laneid_ty)]
    pub laneid: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'a>,
    #[region(name = "warpRegion")]
    pub warp_region: RegionId,
    #[dtype(is = index)]
    pub laneid_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for WarpExecuteOnLane0Op<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Attribute::Int { lit, .. } = &self.warp_size else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.laneid)?;
        write!(p, ")[{lit}]")?;
        if !self.args.is_empty() {
            p.write_str(" args(")?;
            p.values(&self.args, ", ")?;
            write!(p, " : {})", crate::printer::Sep(&self.args_ty, ", "))?;
        }
        if !self.results.is_empty() {
            write!(p, " -> ({})", crate::printer::Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body_with_args(self.warp_region, "gpu.yield")?;
        } else {
            p.region(self.warp_region, true)?;
        }
        p.attr_dict("", &self.attrs, &["warp_size"])?;
        p.loc(&self.loc)
    }
}

impl Parse for WarpExecuteOnLane0Op<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let laneid = p.value()?;
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        let (mut args, mut args_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("args") {
            p.expect("(")?;
            args = super::hand::values(p)?;
            p.expect(":")?;
            args_ty = super::hand::types(p)?;
            p.expect(")")?;
        }
        if args.len() != args_ty.len() {
            return p.err("as many types as args");
        }
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let warp_region = p.region()?;
        p.close_region(warp_region, "gpu.yield");
        let warp_size = Attribute::of_int(size.into(), Type::int(64));
        let op = WarpExecuteOnLane0Op { laneid, args, warp_size, warp_region, laneid_ty: Type::Index, args_ty, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

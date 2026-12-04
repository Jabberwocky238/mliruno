#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("gpu.launch_func", custom, results(async_token), traits(AttrSizedOperandSegments), ods("kernel" = C::SymbolRef, "cooperative" = C::Unit))]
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
    pub(super) fn token() -> Type<'a> {
        Type::Extended(alloc::boxed::Box::new(crate::common::Extended { name: "gpu.async.token".into(), body: None, params: Vec::new() }))
    }

    pub(super) fn triple(p: &mut Parser<'a, '_>) -> R<[ValueId; 3]> {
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

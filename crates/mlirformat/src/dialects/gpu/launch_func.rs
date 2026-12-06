use super::*;

/// `gpu.launch_func [async [..]] [<%obj : t>] @mod::@kern [clusters in (..)] blocks in (..) threads in (..) [: t]
///   [dynamic_shared_memory_size %s] [cooperative] [args(%a : t, ..)] {attrs}`（空格与 mlir-opt 一致）
#[mlir::op(
    "gpu.launch_func",
    results(async_token),
    traits(AttrSizedOperandSegments)
)]
pub struct LaunchFunc {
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
    pub kernel: Attribute<'static>,
    pub cooperative: bool,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'static>>,
    #[dtype(name = "gridSizeX_ty")]
    pub grid_size_x_ty: Type<'static>,
    #[dtype(name = "clusterSizeX_ty")]
    pub cluster_size_x_ty: Vec<Type<'static>>,
    #[dtype(name = "clusterSizeY_ty")]
    pub cluster_size_y_ty: Vec<Type<'static>>,
    #[dtype(name = "clusterSizeZ_ty")]
    pub cluster_size_z_ty: Vec<Type<'static>>,
    #[dtype(name = "dynamicSharedMemorySize_ty", is = i32)]
    pub dynamic_shared_memory_size_ty: Type<'static>,
    #[dtype(name = "kernelOperands_ty")]
    pub kernel_operands_ty: Vec<Type<'static>>,
    #[dtype(name = "asyncObject_ty")]
    pub async_object_ty: Vec<Type<'static>>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'static>>,
}

/// `(%a, %b, %c)`
fn triple<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<[ValueId; 3], ParseError> {
    p.expect("(")?;
    let a = p.value(ssa)?;
    p.expect(",")?;
    let b = p.value(ssa)?;
    p.expect(",")?;
    let c = p.value(ssa)?;
    p.expect(")")?;
    Ok([a, b, c])
}

impl<'a> IRParse<'a> for LaunchFunc {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let token = crate::Cursor::fixed_type("!gpu.async.token");
        let mut f = LaunchFunc::default();
        if p.eat_kw("async") {
            f.async_token.push(token.clone());
        }
        if p.eat("[") {
            f.async_dependencies = p.list("]", |p| p.value(ssa))?;
        }
        if p.eat("<") {
            f.async_object.push(p.value(ssa)?);
            p.expect(":")?;
            f.async_object_ty.push(p.ty()?.into_static());
            p.expect(">")?;
        }
        f.kernel = p.attr()?.into_static();
        let clusters = if p.eat_kw("clusters") {
            p.expect_lit("in")?;
            Some(triple(p, ssa)?)
        } else {
            None
        };
        p.expect_lit("blocks")?;
        p.expect_lit("in")?;
        [f.grid_size_x, f.grid_size_y, f.grid_size_z] = triple(p, ssa)?;
        p.expect_lit("threads")?;
        p.expect_lit("in")?;
        [f.block_size_x, f.block_size_y, f.block_size_z] = triple(p, ssa)?;
        f.grid_size_x_ty = if p.eat(":") { p.ty()?.into_static() } else { Type::Index };
        if let Some([x, y, z]) = clusters {
            (f.cluster_size_x, f.cluster_size_y, f.cluster_size_z) = (vec![x], vec![y], vec![z]);
            let t = vec![f.grid_size_x_ty.clone()];
            (f.cluster_size_x_ty, f.cluster_size_y_ty, f.cluster_size_z_ty) = (t.clone(), t.clone(), t);
        }
        if p.eat_kw("dynamic_shared_memory_size") {
            f.dynamic_shared_memory_size.push(p.value(ssa)?);
        }
        f.dynamic_shared_memory_size_ty = Type::int(32);
        f.cooperative = p.eat_kw("cooperative");
        if p.eat_kw("args") {
            p.expect("(")?;
            for (v, t) in p.list(")", |p| {
                let v = p.value(ssa)?;
                p.expect(":")?;
                Ok((v, p.ty()?.into_static()))
            })? {
                f.kernel_operands.push(v);
                f.kernel_operands_ty.push(t);
            }
        }
        f.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        f.async_dependencies_ty = vec![token; f.async_dependencies.len()];
        // 先用后定义的值取读到的类型
        let index = f.grid_size_x_ty.clone();
        for v in [f.grid_size_x, f.grid_size_y, f.grid_size_z, f.block_size_x, f.block_size_y, f.block_size_z].into_iter().chain(f.cluster_size_x.iter().chain(&f.cluster_size_y).chain(&f.cluster_size_z).copied()) {
            p.typed(ssa, v, index.clone());
        }
        for (v, t) in f.async_dependencies.iter().zip(&f.async_dependencies_ty) {
            p.typed(ssa, *v, t.clone());
        }
        for (v, t) in f.async_object.iter().zip(&f.async_object_ty).chain(f.kernel_operands.iter().zip(&f.kernel_operands_ty)) {
            p.typed(ssa, *v, t.clone());
        }
        for v in &f.dynamic_shared_memory_size {
            p.typed(ssa, *v, Type::int(32));
        }
        Ok(f)
    }
}

impl IRPrint for LaunchFunc {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        if !self.async_token.is_empty() {
            out.push_str("async");
        }
        if !self.async_dependencies.is_empty() {
            out.push_str(&format!("{}[{}]", if self.async_token.is_empty() { "" } else { " " }, p.values(&self.async_dependencies)));
        }
        if let Some(o) = self.async_object.first() {
            out.push_str(&format!("<{} : {}>", p.value(*o), ssa.value_type(*o)));
        }
        out.push_str(&format!(" {}", self.kernel));
        if let ([x], [y], [z]) = (&self.cluster_size_x[..], &self.cluster_size_y[..], &self.cluster_size_z[..]) {
            out.push_str(&format!(" clusters in ({}, {}, {})", p.value(*x), p.value(*y), p.value(*z)));
        }
        out.push_str(&format!(" blocks in ({}, {}, {})", p.value(self.grid_size_x), p.value(self.grid_size_y), p.value(self.grid_size_z)));
        out.push_str(&format!(" threads in ({}, {}, {})", p.value(self.block_size_x), p.value(self.block_size_y), p.value(self.block_size_z)));
        out.push(' ');
        let index = ssa.value_type(self.grid_size_x);
        if *index != Type::Index {
            out.push_str(&format!(": {index}"));
        }
        if let Some(s) = self.dynamic_shared_memory_size.first() {
            out.push_str(&format!(" dynamic_shared_memory_size {}", p.value(*s)));
        }
        if self.cooperative {
            out.push_str(" cooperative");
        }
        out.push(' ');
        if !self.kernel_operands.is_empty() {
            let parts: Vec<String> = self.kernel_operands.iter().map(|v| format!("{} : {}", p.value(*v), ssa.value_type(*v))).collect();
            out.push_str(&format!("args({})", parts.join(", ")));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}

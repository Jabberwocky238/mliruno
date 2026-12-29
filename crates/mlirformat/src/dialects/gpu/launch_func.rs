use super::*;

/// `gpu.launch_func [async [..]] [<%obj : t>] @mod::@kern [clusters in (..)] blocks in (..) threads in (..) [: t]
///   [dynamic_shared_memory_size %s] [cooperative] [args(%a : t, ..)] {attrs}`（空格与 mlir-opt 一致）
#[mlir::op(
    "gpu.launch_func",
    traits(AllTypesMatch(grid_size_x, grid_size_y, grid_size_z, block_size_x, block_size_y, block_size_z))
)]
pub struct LaunchFunc {
    #[name = "asyncDependencies"]
    pub async_dependencies: Vec<ValueId>,
    #[name = "gridSizeX"]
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
    #[name = "kernelOperands"]
    pub kernel_operands: Vec<ValueId>,
    #[name = "asyncObject"]
    pub async_object: Vec<ValueId>,
    pub kernel: Attr,
    pub cooperative: bool,
    #[name = "asyncToken"]
    pub async_token: Option<Ty>,
}

/// `(%a, %b, %c)`
fn triple<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<[ValueId; 3], ParseError> {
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
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let token = crate::Cursor::fixed_type(ssa.cfg().interners(), "!gpu.async.token");
        let mut f = LaunchFunc::default();
        let (mut async_object_ty, mut kernel_operands_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("async") {
            f.async_token = Some(token);
        }
        if p.eat("[") {
            f.async_dependencies = p.list("]", |p| p.value(ssa))?;
        }
        if p.eat("<") {
            f.async_object.push(p.value(ssa)?);
            p.expect(":")?;
            async_object_ty.push(p.ty()?);
            p.expect(">")?;
        }
        f.kernel = p.attr()?;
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
        let grid_size_x_ty = if p.eat(":") { p.ty()? } else { Ty::INDEX };
        if let Some([x, y, z]) = clusters {
            (f.cluster_size_x, f.cluster_size_y, f.cluster_size_z) = (vec![x], vec![y], vec![z]);
        }
        if p.eat_kw("dynamic_shared_memory_size") {
            f.dynamic_shared_memory_size.push(p.value(ssa)?);
        }
        f.cooperative = p.eat_kw("cooperative");
        if p.eat_kw("args") {
            p.expect("(")?;
            for (v, t) in p.list(")", |p| {
                let v = p.value(ssa)?;
                p.expect(":")?;
                Ok((v, p.ty()?))
            })? {
                f.kernel_operands.push(v);
                kernel_operands_ty.push(t);
            }
        }
        f.attrs = p.opt_dict()?;
        let async_dependencies_ty = vec![token; f.async_dependencies.len()];
        // 先用后定义的值取读到的类型
        let index = grid_size_x_ty;
        for v in [f.grid_size_x, f.grid_size_y, f.grid_size_z, f.block_size_x, f.block_size_y, f.block_size_z].into_iter().chain(f.cluster_size_x.iter().chain(&f.cluster_size_y).chain(&f.cluster_size_z).copied()) {
            p.typed(ssa, v, index);
        }
        for (v, t) in f.async_dependencies.iter().zip(&async_dependencies_ty) {
            p.typed(ssa, *v, *t);
        }
        for (v, t) in f.async_object.iter().zip(&async_object_ty).chain(f.kernel_operands.iter().zip(&kernel_operands_ty)) {
            p.typed(ssa, *v, *t);
        }
        for v in &f.dynamic_shared_memory_size {
            p.typed(ssa, *v, Ty::I32);
        }
        Ok(f)
    }
}

impl IRPrint for LaunchFunc {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = String::from(" ");
        if !self.async_token.is_none() {
            out.push_str("async");
        }
        if !self.async_dependencies.is_empty() {
            out.push_str(&format!("{}[{}]", if self.async_token.is_none() { "" } else { " " }, p.values(&self.async_dependencies)));
        }
        if let Some(o) = self.async_object.first() {
            out.push_str(&format!("<{} : {}>", p.value(*o), Printer::type_text(itn, ssa.value(*o).ty())));
        }
        out.push_str(&format!(" {}", Printer::attr_text(itn, self.kernel)));
        if let ([x], [y], [z]) = (&self.cluster_size_x[..], &self.cluster_size_y[..], &self.cluster_size_z[..]) {
            out.push_str(&format!(" clusters in ({}, {}, {})", p.value(*x), p.value(*y), p.value(*z)));
        }
        out.push_str(&format!(" blocks in ({}, {}, {})", p.value(self.grid_size_x), p.value(self.grid_size_y), p.value(self.grid_size_z)));
        out.push_str(&format!(" threads in ({}, {}, {})", p.value(self.block_size_x), p.value(self.block_size_y), p.value(self.block_size_z)));
        out.push(' ');
        let index = ssa.value(self.grid_size_x).ty();
        if index != Ty::INDEX {
            out.push_str(&format!(": {}", Printer::type_text(itn, index)));
        }
        if let Some(s) = self.dynamic_shared_memory_size.first() {
            out.push_str(&format!(" dynamic_shared_memory_size {}", p.value(*s)));
        }
        if self.cooperative {
            out.push_str(" cooperative");
        }
        out.push(' ');
        if !self.kernel_operands.is_empty() {
            let parts: Vec<String> = self.kernel_operands.iter().map(|v| format!("{} : {}", p.value(*v), Printer::type_text(itn, ssa.value(*v).ty()))).collect();
            out.push_str(&format!("args({})", parts.join(", ")));
        }
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out
    }
}

use super::*;

/// Equivalent to `MPI_Isend(ptr, size, dtype, dest, tag, comm)`
#[mlir::op(
    "mpi.isend",
    traits(Reads(ref_), ReadsAny, WritesAny, AnyMemRef(ref_), I32(tag, dest), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval), AnyTypeOf<MPI_Request>(req))
)]
pub struct ISendOp {
    #[name = "ref"]
    pub ref_: ValueId,
    pub tag: ValueId,
    pub dest: ValueId,
    pub comm: ValueId,
    /// 可选的 `!mpi.retval`（0 或 1 个）
    pub retval: Vec<Type<'static>>,
    pub req: Type<'static>,
}

impl<'a> IRParse<'a> for ISendOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let [ref_, tag, dest, comm] = parse_operands(p, ssa, 4)?[..] else { return p.err("operand count") };
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        for (i, &v) in [ref_, tag, dest].iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        let (retval, req) = parse_results(p)?;
        Ok(ISendOp { ref_, tag, dest, comm, retval, req, attrs })
    }
}

impl IRPrint for ISendOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ops: Vec<String> = [self.ref_, self.tag, self.dest, self.comm].iter().map(|&v| p.value(v)).collect();
        alloc::format!("({}){} : {}{}", ops.join(", "), p.attr_dict(&self.attrs, &[]), alloc::format!("{} -> ", [alloc::format!("{}", ssa.value(self.ref_).ty()), alloc::format!("{}", ssa.value(self.tag).ty()), alloc::format!("{}", ssa.value(self.dest).ty())].join(", ")), print_results(&self.retval, &self.req))
    }
}

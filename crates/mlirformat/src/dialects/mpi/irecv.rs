use super::*;

/// Equivalent to `MPI_Irecv(ptr, size, dtype, source, tag, comm, &req)`
#[mlir::op(
    "mpi.irecv",
    traits(Writes(ref_), ReadsAny, WritesAny, AnyMemRef(ref_), I32(tag, source), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval), AnyTypeOf<MPI_Request>(req))
)]
pub struct IRecvOp {
    #[name = "ref"]
    pub ref_: ValueId,
    pub tag: ValueId,
    pub source: ValueId,
    pub comm: ValueId,
    /// 可选的 `!mpi.retval`（0 或 1 个）
    pub retval: Vec<Ty>,
    pub req: Ty,
}

impl<'a> IRParse<'a> for IRecvOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let [ref_, tag, source, comm] = parse_operands(p, ssa, 4)?[..] else { return p.err("operand count") };
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        for (i, &v) in [ref_, tag, source].iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        let (retval, req) = parse_results(p)?;
        Ok(IRecvOp { ref_, tag, source, comm, retval, req, attrs })
    }
}

impl IRPrint for IRecvOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ops: Vec<String> = [self.ref_, self.tag, self.source, self.comm].iter().map(|&v| p.value(v)).collect();
        alloc::format!("({}){} : {}{}", ops.join(", "), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]), alloc::format!("{} -> ", Printer::types_text(ssa.cfg().interners(), [self.ref_, self.tag, self.source].map(|v| ssa.value(v).ty()))), print_results(ssa, &self.retval, self.req))
    }
}

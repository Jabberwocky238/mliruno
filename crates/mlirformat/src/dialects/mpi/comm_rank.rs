use super::*;

/// Get the current rank, equivalent to `MPI_Comm_rank(comm, &rank)`
#[mlir::op(
    "mpi.comm_rank",
    traits(AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval), I32(rank))
)]
pub struct CommRankOp {
    pub comm: ValueId,
    /// 可选的 `!mpi.retval`（0 或 1 个）
    pub retval: Vec<Type<'static>>,
    pub rank: Type<'static>,
}

impl<'a> IRParse<'a> for CommRankOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let [comm] = parse_operands(p, ssa, 1)?[..] else { return p.err("operand count") };
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let (retval, rank) = parse_results(p)?;
        Ok(CommRankOp { comm, retval, rank, attrs })
    }
}

impl IRPrint for CommRankOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ops: Vec<String> = [self.comm].iter().map(|&v| p.value(v)).collect();
        alloc::format!("({}){} : {}{}", ops.join(", "), p.attr_dict(&self.attrs, &[]), "", print_results(&self.retval, &self.rank))
    }
}

use super::*;

/// Partition the group associated with the given communicator into disjoint subgroups
#[mlir::op(
    "mpi.comm_split",
    traits(ReadsAny, WritesAny, AnyTypeOf<MPI_Comm>(comm, newcomm), I32(color, key), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct CommSplitOp {
    pub comm: ValueId,
    pub color: ValueId,
    pub key: ValueId,
    /// 可选的 `!mpi.retval`（0 或 1 个）
    pub retval: Vec<Type<'static>>,
    pub newcomm: Type<'static>,
}

impl<'a> IRParse<'a> for CommSplitOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let [comm, color, key] = parse_operands(p, ssa, 3)?[..] else { return p.err("operand count") };
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let (retval, newcomm) = parse_results(p)?;
        Ok(CommSplitOp { comm, color, key, retval, newcomm, attrs })
    }
}

impl IRPrint for CommSplitOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ops: Vec<String> = [self.comm, self.color, self.key].iter().map(|&v| p.value(v)).collect();
        alloc::format!("({}){} : {}{}", ops.join(", "), p.attr_dict(&self.attrs, &[]), "", print_results(&self.retval, &self.newcomm))
    }
}

use super::*;

/// Get the size of the group associated to the communicator, equivalent to `MPI_Comm_size(comm, &size)`
#[mlir::op(
    "mpi.comm_size",
    traits(AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval), I32(size))
)]
pub struct CommSizeOp {
    pub comm: ValueId,
    /// 可选的 `!mpi.retval`（0 或 1 个）
    pub retval: Vec<Type<'static>>,
    pub size: Type<'static>,
}

impl<'a> IRParse<'a> for CommSizeOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let [comm] = parse_operands(p, ssa, 1)?[..] else { return p.err("operand count") };
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let (retval, size) = parse_results(p)?;
        Ok(CommSizeOp { comm, retval, size, attrs })
    }
}

impl IRPrint for CommSizeOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ops: Vec<String> = [self.comm].iter().map(|&v| p.value(v)).collect();
        alloc::format!("({}){} : {}{}", ops.join(", "), p.attr_dict(&self.attrs, &[]), "", print_results(&self.retval, &self.size))
    }
}

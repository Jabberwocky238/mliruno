use alloc::string::String;


/// The checks of MLIR's OpenMP op verifiers that read only operand counts and entry blocks
pub(crate) struct Omp;

/// The checks of omp's ops, each called by its op's `VerifyOp`, on the SSA
impl Omp {
    /// How many operands the group `name` of `op` has (none where it has no such group)
    pub(super) fn group_size<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, name: &str) -> usize {
        ssa.spec(op).operands.iter().position(|g| g.name == name).map_or(0, |k| ssa.operand_group(op, k).len())
    }

    /// `allocate` and `allocator` variables of equal sizes
    pub(super) fn allocate<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Result<(), String> {
        if Self::group_size(ssa, op, "allocate_vars") != Self::group_size(ssa, op, "allocator_vars") {
            // (MLIR's `emitError`, not `emitOpError`)
            return Err("expected equal sizes for allocate and allocator variables".into());
        }
        Ok(())
    }

    /// `BlockArgOpenMPOpInterface`: an entry block argument at least for each operand of `clauses`
    pub(super) fn block_args<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, clauses: &[&str]) -> Result<(), String> {
        let Some(&r) = ssa.regions(op).first() else { return Ok(()) };
        let want: usize = clauses.iter().map(|c| Self::group_size(ssa, op, c)).sum();
        let have = ssa.blocks(r).first().map_or(0, |b| ssa.args(*b).len());
        if have < want {
            return Err(alloc::format!("expected at least {want} entry block argument(s)"));
        }
        Ok(())
    }
}

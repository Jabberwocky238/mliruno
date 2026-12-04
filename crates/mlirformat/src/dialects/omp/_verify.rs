use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's OpenMP op verifiers that read only operand counts and entry blocks
pub(crate) struct Omp;

/// The ops whose verifier asks for as many `allocator_vars` as `allocate_vars`
const ALLOCATE: &[&str] = &["omp.distribute", "omp.parallel", "omp.scope", "omp.sections", "omp.single", "omp.taskloop.context", "omp.teams"];

/// The ops of `BlockArgOpenMPOpInterface`, with the clauses whose operands its entry block
/// takes as arguments (`omp.section` takes its parent's: not here)
const BLOCK_ARGS: &[(&str, &[&str])] = &[
    ("omp.distribute", &["private_vars"]),
    ("omp.loop", &["private_vars", "reduction_vars"]),
    ("omp.parallel", &["private_vars", "reduction_vars"]),
    ("omp.scope", &["private_vars", "reduction_vars"]),
    ("omp.sections", &["private_vars", "reduction_vars"]),
    ("omp.simd", &["private_vars", "reduction_vars"]),
    ("omp.single", &["private_vars"]),
    // (its `map` clause has no block argument)
    ("omp.target_data", &["use_device_addr_vars", "use_device_ptr_vars"]),
    ("omp.target", &["has_device_addr_vars", "host_eval_vars", "in_reduction_vars", "map_vars", "private_vars"]),
    ("omp.task", &["in_reduction_vars", "private_vars"]),
    ("omp.taskgroup", &["task_reduction_vars"]),
    ("omp.taskloop.context", &["in_reduction_vars", "private_vars", "reduction_vars"]),
    ("omp.teams", &["private_vars", "reduction_vars"]),
    ("omp.wsloop", &["private_vars", "reduction_vars"]),
];

impl Omp {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// Each operand group's size by its name, as `operandSegmentSizes` gives them
    pub(super) fn sizes(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Option<Vec<(&'static str, usize)>> {
        let sizes = crate::op::operand_segments(op)?;
        let schema = (v.opt().template(&op.name)?.schema)();
        let names: Vec<&'static str> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).map(|f| f.name).collect();
        (names.len() == sizes.len()).then(|| names.into_iter().zip(sizes).collect())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some(sizes) = Self::sizes(v, op) else { return Ok(()) };
        let size = |name: &str| sizes.iter().find(|(n, _)| *n == name).map_or(0, |(_, k)| *k);
        if op.name == "omp.tile" {
            if size("applyees") == 0 {
                return Err("must apply to at least one loop".into());
            }
            if size("sizes") != size("applyees") {
                return Err("there must be one tile size for each applyee".into());
            }
        }
        if op.name == "omp.fuse" && size("applyees") < 2 {
            return Err("must apply to at least two loops".into());
        }
        if ALLOCATE.contains(&&*op.name) && size("allocate_vars") != size("allocator_vars") {
            // (MLIR's `emitError`, not `emitOpError`)
            return Err("expected equal sizes for allocate and allocator variables".into());
        }
        if let Some((_, clauses)) = BLOCK_ARGS.iter().find(|(n, _)| *n == op.name)
            && let Some(ir) = v.ir()
            && let Some(r) = op.regions.first()
        {
            let want: usize = clauses.iter().map(|c| size(c)).sum();
            let have = ir.blocks(*r).first().map_or(0, |b| ir.node(*b).args.len());
            if have < want {
                return Err(format!("expected at least {want} entry block argument(s)"));
            }
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Omp {
    #[inline]
    fn namespace(&self) -> &str {
        "omp"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

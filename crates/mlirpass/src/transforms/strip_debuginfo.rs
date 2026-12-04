//! `strip-debuginfo` (upstream `StripDebugInfo.cpp`): every location in the op, of ops and of
//! block arguments, becomes unknown

use alloc::vec::Vec;
use mlircontext::{Error, OpId, Registry, Str, ValueId, SSA};
use moremath::Executor;

use crate::pass::Options;

pub(super) fn run<'a, O: Registry, X: Executor + Sync>(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
    let unknown: Str<'a> = Str::from("unknown");
    let ops: Vec<OpId> = ssa.preorder(op).collect();
    for o in ops {
        ssa.set_loc(o, Some(unknown.clone()));
        let args: Vec<ValueId> = ssa.regions(o).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.args(*b).iter().copied()).collect();
        for v in args {
            ssa.set_value_loc(v, Some(unknown.clone()));
        }
    }
    Ok(())
}

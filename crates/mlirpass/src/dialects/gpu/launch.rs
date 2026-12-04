//! `gpu.launch`: its canonicalization pattern (upstream `FoldLaunchArguments`): a block or thread
//! id along a dimension of size 1 is 0

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, OperationState, Type};
use mlirformat::{arith, gpu::LaunchOp};

use super::_canonicalize::{int_constant, GpuRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldLaunchArguments`
pub struct FoldLaunchArguments;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for FoldLaunchArguments {
    const NAME: &'static str = "FoldLaunchArguments";

    fn matches(op: &O) -> bool {
        Contains::<LaunchOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let entry = b.blocks(b.region(op, 0))[0];
        let args = b.args(entry).to_vec();
        let sizes = [LaunchOp::grid_size_x(b, op), LaunchOp::grid_size_y(b, op), LaunchOp::grid_size_z(b, op), LaunchOp::block_size_x(b, op), LaunchOp::block_size_y(b, op), LaunchOp::block_size_z(b, op)];
        let pairs: Vec<_> = args.iter().copied().zip(sizes).collect();
        let mut zero = None;
        for (id, size) in pairs {
            if int_constant(rw.ssa(), size) != Some(1) || !rw.ssa().has_uses(id) {
                continue;
            }
            let z = match zero {
                Some(z) => z,
                None => {
                    rw.set_start(entry);
                    let state: OperationState<'a> = arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None);
                    let z = rw.put(arith::Constant { value: Attribute::index(0) }, state);
                    zero = Some(z);
                    z
                }
            };
            rw.replace_all_uses(id, z);
        }
        zero.is_some()
    }
}

impl<'a, O: GpuRegistry<'a>> Canonicalize<'a, O> for LaunchOp<'a> {
    type Patterns = (FoldLaunchArguments, ());
}

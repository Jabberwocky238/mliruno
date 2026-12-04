use alloc::vec::Vec;

use mlirformat::acc::{AtomicUpdateOp, AtomicWriteOp, EnterDataOp, ExitDataOp, HostDataOp, KernelEnvironmentOp, UpdateOp, WaitOp, YieldOp};
use mlirformat::{Op, Type};

use crate::{OpId, Rewriter, ValueId};

/// An acc op run only if its optional `if` condition holds
trait IfCond<'a>: Op<'a> {
    fn cond(&self) -> &Vec<ValueId>;
    fn cond_mut(&mut self) -> &mut Vec<ValueId>;
}

macro_rules! if_cond {
    ($($op:ident),*) => {$(
        impl<'a> IfCond<'a> for $op<'a> {
            fn cond(&self) -> &Vec<ValueId> {
                &self.if_cond
            }

            fn cond_mut(&mut self) -> &mut Vec<ValueId> {
                &mut self.if_cond
            }
        }
    )*};
}

if_cond!(EnterDataOp, ExitDataOp, UpdateOp, HostDataOp);

pub struct AccCanon;

impl AccCanon {
    /// The value of `op`'s `if` condition, if it has one that is a constant
    fn constant_if<'a, T: IfCond<'a>>(rw: &Rewriter<'_, 'a>, op: OpId) -> Option<bool> {
        let b = &*rw.body;
        let &[c] = b[op].typed::<T>()?.cond().as_slice() else { return None };
        b.int_constant(c).map(|v| v != 0)
    }

    fn drop_if<'a, T: IfCond<'a>>(rw: &mut Rewriter<'_, 'a>, op: OpId) {
        rw.update::<T>(op, |o| o.cond_mut().clear());
    }

    fn constant_if_condition<'a, T: IfCond<'a>>(rw: &mut Rewriter<'_, 'a>, op: OpId) -> bool {
        let Some(c) = Self::constant_if::<T>(rw, op) else { return false };
        if c {
            Self::drop_if::<T>(rw, op);
        } else {
            rw.erase_op(op);
        }
        true
    }
}

#[crate::patterns]
impl AccCanon {
    #[rewrite(EnterDataOp, name = "RemoveConstantIfConditionEnterData")]
    fn remove_constant_if_enter_data<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: EnterDataOp<'a>) -> bool {
        Self::constant_if_condition::<EnterDataOp>(rw, op)
    }

    #[rewrite(ExitDataOp, name = "RemoveConstantIfConditionExitData")]
    fn remove_constant_if_exit_data<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: ExitDataOp<'a>) -> bool {
        Self::constant_if_condition::<ExitDataOp>(rw, op)
    }

    #[rewrite(UpdateOp, name = "RemoveConstantIfConditionUpdate")]
    fn remove_constant_if_update<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: UpdateOp<'a>) -> bool {
        Self::constant_if_condition::<UpdateOp>(rw, op)
    }

    #[rewrite(HostDataOp, name = "RemoveConstantIfConditionWithRegionHostData")]
    fn remove_constant_if_host_data<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, h: HostDataOp<'a>) -> bool {
        let Some(c) = Self::constant_if::<HostDataOp>(rw, op) else { return false };
        if c {
            Self::drop_if::<HostDataOp>(rw, op);
            return true;
        }
        let block = rw.body[h.region].blocks[0];
        let term = rw.body.last_op(block).expect("a terminator");
        let parent = rw.body[op].parent.expect("placed");
        rw.inline_block_before(block, parent, Some(op), &[]);
        let results = rw.body[term].operands().to_vec();
        rw.replace_op(op, &results);
        rw.erase_op(term);
        true
    }

    #[rewrite(AtomicUpdateOp, name = "AccAtomicUpdate")]
    fn atomic_update<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, u: AtomicUpdateOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(&block) = b[u.region].blocks.first() else { return false };
        let Some(first) = b.first_op(block) else { return false };
        let Some(y) = b[first].typed::<YieldOp>() else { return false };
        let (Some(&yielded), Some(&arg)) = (y.operands.first(), b[block].args.first()) else { return false };
        if yielded == arg {
            rw.erase_op(op);
            return true;
        }
        let (x_ty, expr_ty) = (u.x_ty.clone(), b[yielded].ty.clone());
        rw.set_before(op);
        rw.emit(AtomicWriteOp::new(u.x, yielded, u.if_cond.clone(), x_ty, expr_ty, Type::int(1)));
        rw.erase_op(op);
        true
    }

    #[rewrite(KernelEnvironmentOp)]
    fn remove_empty_kernel_environment<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, k: KernelEnvironmentOp<'a>) -> bool {
        let b = &*rw.body;
        let block = b[k.region].blocks[0];
        if b.first_op(block).is_some() {
            return false;
        }
        if k.wait_operands.is_empty() && !k.wait_only {
            rw.erase_op(op);
            return true;
        }
        let ty = |vs: &[ValueId]| vs.iter().map(|v| b[*v].ty.clone()).collect::<Vec<_>>();
        let wait = WaitOp::new(k.wait_operands.clone(), Vec::new(), k.wait_devnum.clone(), Vec::new(), false, ty(&k.wait_operands), Vec::new(), ty(&k.wait_devnum), Type::int(1));
        rw.set_before(op);
        rw.emit(wait);
        rw.erase_op(op);
        true
    }
}

impl AccCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(RemoveConstantIfConditionEnterData).add(RemoveConstantIfConditionExitData).add(RemoveConstantIfConditionUpdate).add(RemoveConstantIfConditionWithRegionHostData).add(RemoveEmptyKernelEnvironment).add(AccAtomicUpdate);
    }
}

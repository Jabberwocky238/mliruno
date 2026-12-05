//! `convert-openacc-to-scf` (upstream `OpenACCToSCF.cpp`): an `acc.enter_data` / `acc.exit_data` /
//! `acc.update` with an `if` condition: a constant one dropped (true) or the op erased (false),
//! otherwise the op moved, without its condition, into an `scf.if` on it

use alloc::vec::Vec;
use mlircontext::{At, Attribute, Contains, Error, OpId, Type, SSA};
use mlirformat::{acc, arith, scf};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the pass looks at or makes
pub(super) trait AccToScfRegistry<'a>: mlirformat::Registry<'a> + Contains<acc::EnterDataOp<'a>> + Contains<acc::ExitDataOp<'a>> + Contains<acc::UpdateOp<'a>> + Contains<arith::Constant<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> {}

impl<'a, O> AccToScfRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<acc::EnterDataOp<'a>> + Contains<acc::ExitDataOp<'a>> + Contains<acc::UpdateOp<'a>> + Contains<arith::Constant<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> {}

/// upstream's `ExpandIfCondition<T>` (the `if` condition is each op's first operand group)
pub struct ExpandIfCondition<T>(core::marker::PhantomData<T>);

impl<'a, O: AccToScfRegistry<'a> + Contains<T>, T> Pattern<'a, O> for ExpandIfCondition<T> {
    const NAME: &'static str = "ExpandIfCondition";

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(&cond) = rw.ssa().operand_group(op, 0).first() else { return false };
        let constant = rw.ssa().defining_op(cond).and_then(|d| rw.ssa().get::<arith::Constant<'a>>(d)).and_then(|c| match &c.value {
            Attribute::Bool(b) => Some(*b),
            v => v.int().ok().map(|i| i != 0),
        });
        match constant {
            Some(false) => rw.erase_op(op),
            Some(true) => rw.modify(op, |s| s.set_operand_group(op, 0, &[])),
            None => {
                rw.set_before(op);
                let (t, e) = rw.modify(op, |s| (s.create_region(), s.create_region()));
                rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: cond, then_region: t, else_region: e, condition_ty: Type::I1, results: Vec::new() }, Vec::new(), None));
                let b = rw.create_block(t, &[]);
                rw.set_end(b);
                let y = rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: Vec::new(), results_ty: Vec::new() }, Vec::new(), None));
                rw.modify(op, |s| s.set_operand_group(op, 0, &[]));
                rw.move_op(op, At::Before(y));
            }
        }
        true
    }
}

/// `convert-openacc-to-scf`
pub struct ConvertOpenAccToScf;

impl<'a, O: AccToScfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertOpenAccToScf {
    const NAME: &'static str = "convert-openacc-to-scf";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (ExpandIfCondition<acc::EnterDataOp<'a>>, (ExpandIfCondition<acc::ExitDataOp<'a>>, (ExpandIfCondition<acc::UpdateOp<'a>>, ())))> = Selection::all();
        apply_partial_conversion::<O, _, (IsOp<acc::EnterDataOp<'a>>, (IsOp<acc::ExitDataOp<'a>>, (IsOp<acc::UpdateOp<'a>>, ()))), ()>(ssa, op, &patterns)
    }
}

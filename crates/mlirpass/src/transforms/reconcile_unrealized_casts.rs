//! `reconcile-unrealized-casts` (upstream `ReconcileUnrealizedCasts.cpp`): chains of
//! `builtin.unrealized_conversion_cast` that come back to the types they started from are
//! bypassed, and the casts no longer used outside the chains go

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, Error, OpId, Registry, SSA};
use mlirformat::builtin::UnrealizedConversionCast;
use moremath::Executor;

use crate::pass::{Options, Pass};

/// `reconcile-unrealized-casts`
pub struct ReconcileUnrealizedCasts;

impl<'a, O: Registry + Contains<UnrealizedConversionCast<'a>>, X: Executor + Sync> Pass<'a, O, X> for ReconcileUnrealizedCasts {
    const NAME: &'static str = "reconcile-unrealized-casts";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let casts: Vec<OpId> = ssa.preorder(op).skip(1).filter(|o| ssa.is::<UnrealizedConversionCast<'a>>(*o)).collect();
        reconcile_casts(ssa, &casts);
        Ok(())
    }
}

/// The types of `vs`
fn types<'a, O: Registry>(ssa: &SSA<'a, O>, vs: &[mlircontext::ValueId]) -> Vec<mlircontext::Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// Bypasses each chain of `casts` that ends in the types it began from and erases the casts not
/// used outside the set; the casts that stay
pub(crate) fn reconcile_casts<'a, O: Registry + Contains<UnrealizedConversionCast<'a>>>(ssa: &mut SSA<'a, O>, casts: &[OpId]) -> Vec<OpId> {
    let set: BTreeSet<OpId> = casts.iter().copied().collect();
    // the cast producing every input of `c`, when there is one
    let input_cast = |b: &SSA<'a, O>, c: OpId| -> Option<OpId> {
        let first = *b.operands(c).first()?;
        let ic = b.defining_op(first).filter(|o| b.is::<UnrealizedConversionCast<'a>>(*o))?;
        (b.results(ic) == b.operands(c)).then_some(ic)
    };
    for &c in casts {
        let mut next = Some(c);
        while let Some(n) = next {
            if types(ssa, ssa.operands(n)) == types(ssa, ssa.results(c)) {
                if ssa.operands(n).iter().any(|v| ssa.defining_op(*v) == Some(c)) {
                    break;
                }
                let (results, inputs) = (ssa.results(c).to_vec(), ssa.operands(n).to_vec());
                for (r, i) in results.into_iter().zip(inputs) {
                    ssa.replace_all_uses(r, i);
                }
                break;
            }
            next = input_cast(ssa, n);
        }
    }
    let mut live = BTreeSet::new();
    for &c in casts {
        if live.contains(&c) {
            continue;
        }
        let used_outside = ssa.results(c).iter().any(|r| ssa.uses(*r).iter().any(|u| !ssa.is::<UnrealizedConversionCast<'a>>(u.op) || !set.contains(&u.op)));
        if used_outside {
            let mut stack = vec![c];
            while let Some(o) = stack.pop() {
                if live.insert(o) {
                    stack.extend(ssa.operands(o).iter().filter_map(|v| ssa.defining_op(*v)).filter(|d| set.contains(d)));
                }
            }
        }
    }
    let remaining: Vec<OpId> = casts.iter().copied().filter(|c| live.contains(c)).collect();
    // users first: a dead cast may use another, wherever it is; only casts are left to use
    // one, so each round erases some till none is left
    let mut dead: Vec<OpId> = casts.iter().copied().filter(|c| !live.contains(c) && ssa.contains(*c)).collect();
    while !dead.is_empty() {
        let before = dead.len();
        dead.retain(|&c| {
            if ssa.results(c).iter().any(|r| ssa.has_uses(*r)) {
                return true;
            }
            ssa.erase(c);
            false
        });
        if dead.len() == before {
            break;
        }
    }
    remaining
}

//! `spirv-rewrite-inserts` (upstream `RewriteInsertsPass`, SPIRV/Transforms/RewriteInsertsPass.cpp):
//! a chain of `spirv.CompositeInsert`s filling every member of a composite in order becomes one
//! `spirv.CompositeConstruct` of the inserted objects

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, Const, Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::spirv::{self, SpirvType};
use moremath::Executor;

use crate::pass::{Options, Pass};

/// The ops the pass looks at or makes
pub(crate) trait InsertsRegistry<'a>: mlirformat::Registry<'a> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> {}

impl<'a, O> InsertsRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> {}

/// The number of members of composite type `t`
fn composite_len(t: &Type<'_>) -> Option<usize> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { len, .. }) => Some(len as usize),
        Ok(SpirvType::Struct { members: Some(ms), .. }) => Some(ms.len()),
        Ok(SpirvType::Matrix { cols, .. }) => Some(cols as usize),
        Ok(SpirvType::TensorArm { shape: Some(dims), .. }) => Some(dims.iter().product::<i64>() as usize),
        Ok(_) => None,
        Err(()) => matches!(t, Type::Shaped(_)).then(|| t.element_count()).flatten(),
    }
}

/// The one index of insert `op`
fn insert_index<'a, O: InsertsRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<i64> {
    let Attribute::Array(idx) = &ssa.get::<spirv::CompositeInsertOp<'a>>(op)?.indices else { return None };
    let [i] = &idx[..] else { return None };
    Const::try_from(i).ok()?.as_int().map(|v| v.signed() as i64)
}

/// The inserts ending at `op` that fill its composite member by member, in index order
fn insertion_chain<'a, O: InsertsRegistry<'a>>(ssa: &SSA<'a, O>, mut op: OpId) -> Option<Vec<OpId>> {
    let ty = ssa.value_type(ssa.operand(op, 1));
    if matches!(SpirvType::try_from(ty), Ok(SpirvType::CoopMatrix { .. })) {
        return None;
    }
    let n = composite_len(ty)?;
    let mut index = insert_index(ssa, op)?;
    if index + 1 != n as i64 {
        return None;
    }
    let mut chain = vec![op; n];
    loop {
        chain[index as usize] = op;
        if index == 0 {
            return Some(chain);
        }
        op = ssa.defining_op(ssa.operand(op, 1)).filter(|d| ssa.get::<spirv::CompositeInsertOp<'a>>(*d).is_some())?;
        index -= 1;
        if insert_index(ssa, op)? != index {
            return None;
        }
    }
}

/// `spirv-rewrite-inserts`, on a `spirv.module`
pub struct SpirvRewriteInserts;

impl<'a, O: InsertsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvRewriteInserts {
    const NAME: &'static str = "spirv-rewrite-inserts";
    const ANCHOR: Option<&'static str> = Some("spirv.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let chains: Vec<Vec<OpId>> = ssa.postorder(module).into_iter().filter(|o| ssa.get::<spirv::CompositeInsertOp<'a>>(*o).is_some()).filter_map(|o| insertion_chain(ssa, o)).collect();
        for chain in chains {
            let Some(&last) = chain.last() else { continue };
            if chain.iter().any(|o| !ssa.contains(*o)) {
                continue;
            }
            let constituents: Vec<ValueId> = chain.iter().map(|o| ssa.operand(*o, 0)).collect();
            let constituents_ty = constituents.iter().map(|v| ssa.value_type(*v).clone()).collect();
            let result = ssa.value_type(ssa.result(last, 0)).clone();
            let loc = ssa.loc(last).cloned();
            let c = ssa.create(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents, constituents_ty, result }, Vec::new(), loc));
            ssa.insert(c, At::Before(last));
            let (from, to) = (ssa.result(last, 0), ssa.result(c, 0));
            ssa.replace_all_uses(from, to);
            for o in chain.into_iter().rev() {
                if !ssa.has_uses(ssa.result(o, 0)) {
                    ssa.erase(o);
                }
            }
        }
        Ok(())
    }
}

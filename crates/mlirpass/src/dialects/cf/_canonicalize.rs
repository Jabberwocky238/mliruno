//! What cf's canonicalization patterns share (upstream `ControlFlowOps.cpp`): reading the branches
//! around an op, and making branches through each op's `state`

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, BlockId, Const, Contains, Def, OpId, Registry, SSA, Type, ValueId};
use mlirformat::{arith, cf, ub};

use crate::rewrite::Rewriter;

/// mlirformat's registry with the ops cf's patterns look at or make
pub(super) trait CfRegistry<'a>: mlirformat::Registry<'a> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<cf::Assert<'a>> + Contains<arith::Constant<'a>> + Contains<arith::Select<'a>> + Contains<ub::UnreachableOp<'a>> {}

impl<'a, O> CfRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<cf::Assert<'a>> + Contains<arith::Constant<'a>> + Contains<arith::Select<'a>> + Contains<ub::UnreachableOp<'a>> {}

/// The integer an `arith.constant` defining `v` holds
pub(super) fn const_int<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<ApInt> {
    let d = ssa.defining_op(v)?;
    let c = ssa.get::<arith::Constant<'a>>(d)?;
    Const::try_from(&c.value).ok()?.as_int()
}

/// The block whose terminator is the only branch to `b`
pub(super) fn single_predecessor<O: Registry>(ssa: &SSA<'_, O>, b: BlockId) -> Option<BlockId> {
    match ssa.preds(b) {
        [u] => ssa.parent_block(u.op),
        _ => None,
    }
}

/// The block all branches to `b` are in, where they are in one
pub(super) fn unique_predecessor<O: Registry>(ssa: &SSA<'_, O>, b: BlockId) -> Option<BlockId> {
    let preds = ssa.preds(b);
    let first = ssa.parent_block(preds.first()?.op)?;
    preds.iter().all(|u| ssa.parent_block(u.op) == Some(first)).then_some(first)
}

/// The block `op` is in
pub(super) fn parent<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> BlockId {
    ssa.parent_block(op).expect("placed")
}

/// The operands a cf branch `op` passes to its successor `i` (none for an op not of cf's: until
/// mlirformat's `BranchOpInterface` says it of any)
pub(super) fn succ_operands<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, i: usize) -> Vec<ValueId> {
    if ssa.is::<cf::Br<'a>>(op) {
        return cf::Br::parts(ssa, op).dest_operands;
    }
    if ssa.is::<cf::CondBr<'a>>(op) {
        let parts = cf::CondBr::parts(ssa, op);
        return if i == 0 { parts.true_dest_operands } else { parts.false_dest_operands };
    }
    if let Some(s) = ssa.get::<cf::Switch<'a>>(op) {
        let parts = cf::Switch::parts(ssa, op);
        if i == 0 {
            return parts.default_operands;
        }
        let segs = s.case_operand_segments.dense_values().unwrap_or_default();
        let at: usize = segs.iter().take(i - 1).map(|n| *n as usize).sum();
        let n = segs.get(i - 1).map_or(0, |n| *n as usize);
        return parts.case_operands.get(at..at + n).map(<[_]>::to_vec).unwrap_or_default();
    }
    Vec::new()
}

/// Whether `op` is one of cf's branches (whose successor operands `succ_operands` knows)
pub(super) fn is_branch<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    ssa.is::<cf::Br<'a>>(op) || ssa.is::<cf::CondBr<'a>>(op) || ssa.is::<cf::Switch<'a>>(op)
}

/// The terminator of `b` if a `cf.br`
fn br_of<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Option<OpId> {
    ssa.last_op(b).filter(|t| ssa.is::<cf::Br<'a>>(*t))
}

/// A branch to `succ` with `operands` straight on to where `succ` branches (upstream
/// `collapseBranch`): `succ` only a `cf.br` whose block's arguments only it uses, not in a cycle
pub(super) fn collapse_branch<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, succ: BlockId, operands: &[ValueId]) -> Option<(BlockId, Vec<ValueId>)> {
    if ssa.block_len(succ) != 1 {
        return None;
    }
    let br = br_of(ssa, succ)?;
    if ssa.args(succ).iter().any(|a| ssa.uses(*a).iter().any(|u| u.op != br)) {
        return None;
    }
    let dest = ssa.successors(br)[0];
    if dest == succ {
        return None;
    }
    let mut visited = vec![succ, dest];
    let mut next = br_of(ssa, dest);
    while let Some(n) = next {
        let d = ssa.successors(n)[0];
        if visited.contains(&d) {
            return None;
        }
        visited.push(d);
        next = br_of(ssa, d);
    }
    let fwd = succ_operands(ssa, br, 0);
    if ssa.args(succ).is_empty() {
        return Some((dest, fwd));
    }
    let mapped = fwd.iter().map(|v| match ssa.def(*v) {
        Def::Arg(b, i) if b == succ => operands[i as usize],
        _ => *v,
    });
    Some((dest, mapped.collect()))
}

/// The case values of switch `op`
pub(super) fn case_values<'a, O: CfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ApInt>> {
    let s = ssa.get::<cf::Switch<'a>>(op)?;
    let c = Const::try_from(s.case_values.as_ref()?).ok()?;
    let n = c.ty.element_count()?;
    (0..n).map(|i| c.at(i).int()).collect()
}

fn types<'a, O: Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// `op` replaced by `cf.br ^dest(operands)`
pub(super) fn br<'a, O: CfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dest: BlockId, operands: &[ValueId]) -> bool {
    let parts = cf::BrParts { dest, dest_operands: operands.to_vec(), dest_types: types(rw.ssa(), operands) };
    rw.replace_with(op, cf::Br::default(), cf::Br::state(parts, Vec::new(), None));
    true
}

/// `op` replaced by `cf.switch %flag : t, [default: ^d(..), v: ^c(..), ..]`
pub(super) fn switch<'a, O: CfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, flag: ValueId, default: (BlockId, Vec<ValueId>), cases: Vec<(ApInt, BlockId, Vec<ValueId>)>) -> bool {
    let ssa = rw.ssa();
    let flag_ty = ssa.value_type(flag).clone();
    let mut case_operands = Vec::new();
    let mut segs = Vec::new();
    for (_, _, ops) in &cases {
        case_operands.extend(ops);
        segs.push(ops.len() as i32);
    }
    let case_values = (!cases.is_empty()).then(|| {
        let shape = Type::Shaped(alloc::boxed::Box::new(mlircontext::Shaped { kind: mlircontext::ShapedKind::Vector, shape: Some(vec![mlircontext::Dim::Static(cases.len() as i64)]), elem: flag_ty.clone().into(), extras: Vec::new() }));
        let values = cases.iter().map(|c| mlircontext::Scalar::Int(c.0)).collect();
        Attribute::from(Const { ty: shape, values, elements: true })
    });
    let (default_types, case_types) = (types(ssa, &default.1), types(ssa, &case_operands));
    let parts = cf::SwitchParts { flag, default_operands: default.1, case_operands, default_destination: default.0, case_destinations: cases.iter().map(|c| c.1).collect(), flag_ty, default_types, case_types };
    let s = cf::Switch { case_values, case_operand_segments: Attribute::dense_i32(&segs) };
    rw.replace_with(op, s, cf::Switch::state(parts, Vec::new(), None));
    true
}

/// The arguments of `dest` every branch to it passes one value for: their uses take that value. Only cf's branches are read until mlirformat's `BranchOpInterface` says it of any.
pub(super) fn uniform_block_args<'a, O: CfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dest: BlockId) -> bool {
    let b = rw.ssa();
    let preds = b.preds(dest).to_vec();
    if preds.len() < 2 {
        return false;
    }
    let mut replace = Vec::new();
    for (i, arg) in b.args(dest).iter().enumerate() {
        if b.uses(*arg).is_empty() {
            continue;
        }
        let mut common = None;
        for u in &preds {
            if !is_branch(b, u.op) {
                common = None;
                break;
            }
            let val = succ_operands(b, u.op, u.index as usize).get(i).copied();
            if val.is_none() || (common.is_some() && common != val) {
                common = None;
                break;
            }
            common = val;
        }
        if let Some(v) = common.filter(|v| v != arg) {
            replace.push((*arg, v));
        }
    }
    let changed = !replace.is_empty();
    for (arg, v) in replace {
        rw.replace_all_uses(arg, v);
    }
    changed
}

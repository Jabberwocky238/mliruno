use alloc::vec;
use alloc::vec::Vec;
use mlirformat::cf;

use mlirformat::{arith, Attribute, Type};

use crate::{Body, BlockId, OpId, Rewriter, ValueId};
use mlirformat::{ApInt, Const};

impl<'a> Body<'a> {
    pub fn single_predecessor(&self, b: BlockId) -> Option<BlockId> {
        match self.predecessors(b)[..] {
            [(t, _)] => self[t].parent,
            _ => None,
        }
    }

    pub fn unique_predecessor(&self, b: BlockId) -> Option<BlockId> {
        let preds = self.predecessors(b);
        let first = self[preds.first()?.0].parent?;
        preds.iter().all(|(t, _)| self[*t].parent == Some(first)).then_some(first)
    }

    fn terminator(&self, b: BlockId) -> Option<OpId> {
        self.last_op(b)
    }

    fn collapse_branch(&self, succ: BlockId, operands: &[ValueId]) -> Option<(BlockId, Vec<ValueId>)> {
        if self.len_ops(succ) != 1 {
            return None;
        }
        let br = self.terminator(succ).filter(|t| self[*t].is::<cf::Br>())?;
        if self[succ].args.iter().any(|a| self[*a].uses.iter().any(|u| u.op != br)) {
            return None;
        }
        let dest = self[br].successors()[0];
        if dest == succ {
            return None;
        }
        let mut visited = vec![succ, dest];
        let mut next = self.terminator(dest).filter(|t| self[*t].is::<cf::Br>());
        while let Some(n) = next {
            let d = self[n].successors()[0];
            if visited.contains(&d) {
                return None;
            }
            visited.push(d);
            next = self.terminator(d).filter(|t| self[*t].is::<cf::Br>());
        }
        let fwd = &self[br].operands();
        if self[succ].args.is_empty() {
            return Some((dest, fwd.clone().to_vec()));
        }
        let mapped = fwd.iter().map(|v| match self[*v].def {
            crate::Def::Arg(b, i) if b == succ => operands[i as usize],
            _ => *v,
        });
        Some((dest, mapped.collect()))
    }

    fn succ_operands(&self, op: OpId, i: usize) -> Vec<ValueId> {
        self.successor_operands(op, i).map(|r| self[op].operands()[r].to_vec()).unwrap_or_default()
    }

    fn case_values(&self, op: OpId) -> Option<(Const<'a>, Vec<ApInt>)> {
        let c = Const::try_from(&self[op].get("case_values")?).ok()?;
        let n = c.ty.element_count()?;
        let values = (0..n).map(|i| c.at(i).int()).collect::<Option<Vec<_>>>()?;
        Some((c, values))
    }
}

impl<'a> Rewriter<'_, 'a> {
    fn br(&mut self, op: OpId, dest: BlockId, operands: &[ValueId]) -> bool {
        let t = self.body.types(operands);
        self.replace_by(op, cf::Br { dest, dest_operands: operands.to_vec(), dest_types: t, ..Default::default() });
        true
    }

    fn switch(&mut self, op: OpId, flag: ValueId, default: (BlockId, Vec<ValueId>), cases: Vec<(ApInt, BlockId, Vec<ValueId>)>) -> bool {
        let flag_ty = self.body[flag].ty.clone();
        let mut case_operands = Vec::new();
        let mut segs = Vec::new();
        for (_, _, ops) in &cases {
            case_operands.extend(ops);
            segs.push(ops.len() as i32);
        }
        let case_values = (!cases.is_empty()).then(|| {
            let shape = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::Vector, shape: Some(vec![mlirformat::Dim::Static(cases.len() as i64)]), elem: flag_ty.clone().into(), extras: Vec::new() }));
            let values = cases.iter().map(|c| mlirformat::Scalar::Int(c.0)).collect();
            Const { ty: shape, values, elements: true }.into()
        });
        let (dt, ct) = (self.body.types(&default.1), self.body.types(&case_operands));
        let dests = cases.iter().map(|c| c.1).collect();
        self.replace_by(op, cf::Switch { flag, default_operands: default.1, case_operands, default_destination: default.0, case_destinations: dests, case_values, case_operand_segments: Attribute::dense_i32(&segs), flag_ty, default_types: dt, case_types: ct, ..Default::default() });
        true
    }
}

pub struct CfCanon;


impl CfCanon {
    fn uniform_block_args(rw: &mut crate::Rewriter<'_, '_>, dest: crate::BlockId) -> bool {
        let b = &*rw.body;
        let preds = b.predecessors(dest);
        if preds.len() < 2 {
            return false;
        }
        let mut replace = Vec::new();
        for (i, arg) in b[dest].args.iter().enumerate() {
            if b[*arg].uses.is_empty() {
                continue;
            }
            let mut common = None;
            for (t, k) in &preds {
                if !b.has(*t, mlirformat::Trait::BranchOpInterface) {
                    common = None;
                    break;
                }
                let val = b.successor_arg_value(*t, *k, i).flatten();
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

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(AssertTrue);
        set.add(BranchCanonicalize);
        set.add(SimplifyConstCondBranchPred).add(SimplifyPassThroughCondBranch).add(SimplifyCondBranchIdenticalSuccessors).add(SimplifyCondBranchFromCondBranchOnSameCondition).add(CondBranchTruthPropagation).add(DropUnreachableCondBranch).add(SimplifyUniformBlockArguments);
        set.add(SimplifySwitchWithOnlyDefault).add(DropSwitchCasesThatMatchDefault).add(SimplifyConstSwitchValue).add(SimplifyPassThroughSwitch).add(SimplifySwitchFromSwitchOnSameCondition).add(SimplifySwitchFromDefaultSwitchOnSameCondition);
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(dyn mlirformat::interfaces::control_flow_interfaces::BranchOpInterface)]
    fn simplify_uniform_block_arguments(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let succs = rw.body[op].successors().to_vec();
        succs.into_iter().fold(false, |changed, s| CfCanon::uniform_block_args(rw, s) | changed)
    }

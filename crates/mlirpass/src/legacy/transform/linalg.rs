//! The ops of the Linalg transform extension (LinalgTransformOps.cpp) this build applies, and
//! `linalgOpAnchoredEmptyTensorEliminationStep` (Linalg/Transforms/EliminateEmptyTensors.cpp)

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::interfaces::transform_interfaces::{PatternDescriptorOpInterface, TransformOpInterface};
use mlirformat::interfaces::types::{Diagnosed, Operand, TransformResults, TransformState};
use mlirformat::interfaces::Implementations;
use mlirformat::transform::{ApplyEraseUnnecessaryInputsPatternsOp, EliminateLinalgOpAnchoredEmptyTensorsOp};
use mlirformat::{tensor, OpId, ShapedKind, Type};

use crate::{AnalysisState, Body, BodyCx, BufferizationOptions, Def, PatternSet, Rewriter, TraversalConfig, ValueId};

pub(super) fn implement(i: &mut Implementations) {
    mlirformat::implement!(i, BodyCx, EliminateLinalgOpAnchoredEmptyTensorsOp: TransformOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyEraseUnnecessaryInputsPatternsOp: PatternDescriptorOpInterface);
}

/// `transform.structured.eliminate_empty_tensors`: in each target, after a One-Shot analysis,
/// the `tensor.empty` ops LinalgOp inputs come from are replaced by unused outputs
impl<'a> TransformOpInterface<'a, BodyCx> for EliminateLinalgOpAnchoredEmptyTensorsOp<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, _: OpId, _: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let options = BufferizationOptions { allow_return_allocs_from_loops: true, ..BufferizationOptions::default() };
        for target in state.payload_ops(self.target).to_vec() {
            let Ok(analysis) = AnalysisState::analyze(&options, rw.body, target) else {
                return Diagnosed::Silenceable(Some(target), String::from("failed to analyze op"));
            };
            anchored_elimination(rw.body, target, &analysis);
        }
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `transform.apply_patterns.linalg.erase_unnecessary_inputs`
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for ApplyEraseUnnecessaryInputsPatternsOp<'a> {
    fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        crate::EraseUnused::unnecessary_inputs(patterns);
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}

/// `properlyDominates(value, op)`
fn value_dominates(b: &Body<'_>, v: ValueId, op: OpId) -> bool {
    match b[v].def {
        Def::Arg(blk, _) => b.ancestor_in_block(blk, op).is_some(),
        Def::Result(o, _) => b.properly_dominates(o, op),
    }
}

/// `linalgOpAnchoredEmptyTensorEliminationStep`
fn anchored_elimination(b: &mut Body<'_>, root: OpId, state: &AnalysisState<'_>) {
    let mut ops = Vec::new();
    b.walk_post(root, &mut |o| ops.push(o));
    for op in ops {
        if b[op].erased || !super::linalg_op(b, op) {
            continue;
        }
        let Some(maps) = b.indexing_maps(op) else { continue };
        let Some(inits) = b.dps_inits(op) else { continue };
        let reductions = b.iterator_reductions(op, &maps);
        if reductions.iter().any(|r| *r) {
            continue;
        }
        for k in 0..inits.start {
            let input = b[op].operands()[k];
            let ty = b[input].ty.clone();
            if !matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
                continue;
            }
            let config = TraversalConfig { follow_equivalent_only: true, always_include_leaves: false, ..TraversalConfig::default() };
            let mut visited: BTreeSet<Operand> = BTreeSet::new();
            let empties = state.reverse_chain(b, (op, k), &mut |_, v| b.def_of::<tensor::EmptyOp>(v).is_some() && b[v].ty == ty, config, Some(&mut visited));
            if empties.is_empty() {
                continue;
            }
            // getUnusedOutOperand
            let operands = b[op].operands().to_vec();
            let Some(out) = inits.clone().find(|o| !b.payload_uses_operand(op, *o) && b[operands[*o]].ty == ty && maps.get(*o) == maps.get(k)) else { continue };
            let out_v = operands[out];
            if !empties.iter().all(|e| b.def_op(*e).is_some_and(|d| value_dominates(b, out_v, d))) {
                continue;
            }
            for e in &empties {
                b.replace_all_uses(*e, out_v);
            }
            b.set_operand(op, out, input);
            b.set_operand(op, k, empties[0]);
            let region = b[op].regions()[0];
            let blk = b[region].blocks[0];
            let (in_arg, out_arg) = (b[blk].args[k], b[blk].args[out]);
            b.replace_all_uses(in_arg, out_arg);
        }
    }
}

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlirformat::interfaces::subset_op_interface::SubsetInsertionOpInterface;
use mlirformat::interfaces::types::Operand;
use mlirformat::{tensor, Error, Type};

use crate::{pass, AnalysisState, Body, BodyCx, BufferizationOptions, Def, OpId, Rewriter, Run, TraversalConfig, ValueId};

/// `eliminate-empty-tensors` (EmptyTensorElimination.cpp): in each subset insertion whose
/// source bufferizes in place, the `tensor.empty` the source comes from, through equivalent
/// values of its type or casts, is replaced by an extraction of the subset it is inserted into
#[pass("eliminate-empty-tensors")]
pub struct EliminateEmptyTensors;

impl Run for EliminateEmptyTensors {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let module = body[op].is::<mlirformat::builtin::ModuleOp>();
        let options = BufferizationOptions { allow_return_allocs_from_loops: true, function_boundaries: module, ..BufferizationOptions::default() };
        let state = if module { AnalysisState::analyze_module(&options, body, op)? } else { AnalysisState::analyze(&options, body, op)? };
        // the walk is post-order: nested ops before the op holding them
        let mut inserts = Vec::new();
        body.walk_post(op, &mut |o| inserts.push(o));
        for insert in inserts {
            let Some(source) = body.iface::<dyn SubsetInsertionOpInterface<'static, BodyCx>>(insert).map(|i| i.get_source_operand(body, insert)) else { continue };
            if !state.in_place(body, source) {
                continue;
            }
            let config = TraversalConfig { follow_equivalent_only: true, always_include_leaves: false, follow_same_type_or_casts_only: true, ..TraversalConfig::default() };
            let mut visited: BTreeSet<Operand> = BTreeSet::new();
            let empties = state.reverse_chain(body, source, &mut |_, v| body.def_of::<tensor::EmptyOp>(v).is_some(), config, Some(&mut visited));
            for v in empties {
                let Some(empty) = body.def_op(v) else { continue };
                let Some(&(user, k)) = visited.iter().find(|(o, k)| body[*o].operands().get(*k) == Some(&v)) else { continue };
                let Some(mut replacement) = Self::build_subset_extraction(body, insert, empty, user) else { continue };
                if body.def_op(replacement) == Some(empty) {
                    continue;
                }
                let (got, want) = (body[replacement].ty.clone(), body[v].ty.clone());
                if got != want {
                    let same_elem = match (&got, &want) {
                        (Type::Shaped(g), Type::Shaped(w)) => g.elem == w.elem,
                        _ => false,
                    };
                    if !same_elem {
                        continue;
                    }
                    let mut quiet = crate::Quiet;
                    let mut rw = Rewriter::new(body, &mut quiet);
                    match body_def_after(rw.body, replacement) {
                        After::Op(o) => rw.set_after(o),
                        After::Start(b) => rw.set_start(b),
                    }
                    let c = rw.emit(tensor::CastOp { source: replacement, source_ty: got, dest: want, ..Default::default() });
                    replacement = rw.body[c].results[0];
                }
                body.set_operand(user, k, replacement);
            }
        }
        Ok(())
    }
}

enum After {
    Op(OpId),
    Start(crate::BlockId),
}

/// Where `setInsertionPointAfterValue` puts the insertion point
fn body_def_after(b: &Body<'_>, v: ValueId) -> After {
    match b[v].def {
        Def::Result(o, _) => After::Op(o),
        Def::Arg(blk, _) => After::Start(blk),
    }
}

impl EliminateEmptyTensors {
    /// `buildSubsetExtraction`: the subset `insert` inserts into, built at the first point
    /// dominating `user` that its needed values dominate: the empty tensor, or just after one of
    /// those values
    fn build_subset_extraction(body: &mut Body<'_>, insert: OpId, empty: OpId, user: OpId) -> Option<ValueId> {
        let needed = body.iface::<dyn SubsetInsertionOpInterface<'static, BodyCx>>(insert)?.get_values_needed_to_build_subset_extraction(body, insert);
        // else the needed values' definitions move before the user
        let at = match Self::valid_insertion_point(body, empty, user, &needed) {
            Some(at) => at,
            None => {
                Self::move_value_definitions(body, &needed, user)?;
                user
            }
        };
        let loc = body[empty].loc();
        let o = body[insert].op.clone_box();
        let i = body.ctx.interfaces.implementations.cast::<dyn SubsetInsertionOpInterface<'static, BodyCx>>(&*o)?;
        let mut quiet = crate::Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_before(at);
        i.build_subset_extraction(&mut rw, insert, loc)
    }

    /// Whether `v` is defined before `at`
    fn value_dominates(b: &Body<'_>, v: ValueId, at: OpId) -> bool {
        match b[v].def {
            Def::Arg(blk, _) => b.ancestor_in_block(blk, at).is_some(),
            Def::Result(o, _) => b.properly_dominates(o, at),
        }
    }

    /// `moveValueDefinitions` (RegionUtils.cpp): moves the pure ops `values` are computed by, and
    /// that are not yet before `at`, to just before `at`, in program order; `None` (moving
    /// nothing) if a value is an argument after `at`, or one of those ops is not pure, is `at`,
    /// or reads an argument after `at`
    fn move_value_definitions(b: &mut Body<'_>, values: &[ValueId], at: OpId) -> Option<()> {
        let mut slice: BTreeSet<OpId> = BTreeSet::new();
        let mut work: Vec<OpId> = Vec::new();
        for v in values {
            if Self::value_dominates(b, *v, at) {
                continue;
            }
            match b[*v].def {
                Def::Arg(..) => return None,
                Def::Result(o, _) => work.push(o),
            }
        }
        while let Some(o) = work.pop() {
            if slice.contains(&o) || b.properly_dominates(o, at) {
                continue;
            }
            if !b.is_pure(o) {
                return None;
            }
            slice.insert(o);
            let mut used = Vec::new();
            b.walk(o, &mut |n| used.extend(b[n].operands()));
            for u in used {
                if let Def::Result(d, _) = b[u].def
                    && !b.is_ancestor(o, d)
                {
                    work.push(d);
                }
            }
        }
        if slice.contains(&at) {
            return None;
        }
        for o in &slice {
            for v in b[*o].operands() {
                if let Def::Arg(blk, _) = b[v].def
                    && b.ancestor_in_block(blk, at).is_none()
                {
                    return None;
                }
            }
        }
        // program order
        let root = b.parent_op(at).unwrap_or(at);
        let order: Vec<OpId> = b.ops_in(root).into_iter().filter(|o| slice.contains(o)).collect();
        for o in order {
            b.detach(o);
            b.insert_before(o, at);
        }
        Some(())
    }

    fn dominates(b: &Body<'_>, a: OpId, x: OpId) -> bool {
        a == x || b.properly_dominates(a, x)
    }

    /// `neededValuesDominateInsertionPoint`
    fn needed_dominate(b: &Body<'_>, at: OpId, needed: &[ValueId]) -> bool {
        needed.iter().all(|v| match b[*v].def {
            Def::Arg(blk, _) => b.ancestor_in_block(blk, at).is_some(),
            Def::Result(o, _) => b.properly_dominates(o, at),
        })
    }

    /// `findValidInsertionPoint`
    fn valid_insertion_point(b: &Body<'_>, empty: OpId, user: OpId, needed: &[ValueId]) -> Option<OpId> {
        let mut candidates = alloc::vec![Some(empty)];
        for v in needed {
            candidates.push(match b[*v].def {
                Def::Arg(blk, _) => b.block_ops(blk).first().copied(),
                Def::Result(o, _) => b.next_op(o),
            });
        }
        candidates.into_iter().flatten().find(|at| Self::needed_dominate(b, *at, needed) && Self::dominates(b, *at, user))
    }
}

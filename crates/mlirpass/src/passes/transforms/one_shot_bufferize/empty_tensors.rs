//! `EliminateEmptyTensors`：子集插入（`insert_slice` 等）的源原地、且沿等价链往上来自 `tensor.empty` 时，把这个
//! `tensor.empty` 的那处用处换成从插入目的里取出的同一子集，缓冲化后就直接写进目的、省掉一次分配与拷贝
//! （MLIR 的 `-eliminate-empty-tensors`，`EmptyTensorElimination.cpp`）。
//!
//! 先做一次原地分析（模块时带函数边界，允许循环返回新分配）；子集提取插在 `tensor.empty` 处或要用到的值定义之后，
//! 要求这些值支配插入点、插入点支配用处（上游 `findValidInsertionPoint`）；都不行时把这些值的定义挪到用处之前
//! （`moveValueDefinitions`）。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{OpId, ValueId};
use mlirformat::dialects::{builtin, tensor};
use mlircontext::{At, Def};

use crate::analysis::{OneShotAnalyzer, OneShotConfig, OneShotModule};
use crate::passes::transforms::move_definitions::DefinitionMover;
use crate::{BufferAnalysis, BufferizeOptions, Bufferizer, Pass, PassError, PassRewriter, RuleRewriter, Traversal};

/// 消掉能写进插入目的的 `tensor.empty`
#[derive(Default)]
pub struct EliminateEmptyTensors;

impl EliminateEmptyTensors {
    pub fn new() -> Self {
        Self
    }
}

/// 子集提取插在 `p` 前行不行：要用到的值都支配 `p`，`p` 支配用处 `user`
fn valid_insertion(rw: &mut RuleRewriter<'_, '_>, needed: &[ValueId], p: OpId, user: OpId) -> bool {
    let available = |rw: &mut RuleRewriter<'_, '_>, n: ValueId| {
        let ssa = rw.ssa();
        match ssa.value(n).def() {
            Def::Arg(blk, _) => core::iter::once(p).chain(ssa.op(p).ancestors()).any(|o| ssa.op(o).parent_block() == Some(blk)),
            Def::Result(d, _) => rw.op_properly_dominates(d, p),
            Def::Forward(_) => false,
        }
    };
    needed.iter().all(|&n| available(rw, n)) && (p == user || rw.op_properly_dominates(p, user))
}

impl<E: Executor + Sync> Pass<E> for EliminateEmptyTensors {
    fn name(&self) -> &str {
        "eliminate-empty-tensors"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let (ctx, behaviors) = (rw.ctx(), rw.behaviors());
        let module = rw.ssa().op(op).is::<builtin::ModuleOp>();
        let options = &BufferizeOptions { allow_return_allocs_from_loops: true, function_boundaries: module, ..Default::default() };
        let config = OneShotConfig { options, behaviors };
        let state = if module {
            OneShotModule::run(rw, config, ctx, op).map_err(|f| f.pass_error(Pass::<E>::name(self)))?.0
        } else {
            let mut an = OneShotAnalyzer::new(rw, config, ctx);
            an.run(ctx, op).map_err(|f| f.pass_error(Pass::<E>::name(self)))?;
            an.into_state()
        };
        let inserts: Vec<OpId> = {
            let ssa = rw.ssa();
            let a = BufferAnalysis::new(ssa, options, behaviors).with_state(&state);
            ssa.op(op).postorder().into_iter().filter(|&o| a.subset_insertion(o).is_some()).collect()
        };
        for ins in inserts {
            let ssa = rw.ssa();
            if !ssa.op(ins).exists() {
                continue;
            }
            let Some(h) = behaviors.bufferize().handler(ssa, ins) else { continue };
            let mut b = Bufferizer::new(rw.tracked(), options).with_state(&state);
            // 找要换的 `tensor.empty` 用处与插入点
            let (needed, empties) = {
                let a = b.analysis();
                let Some((src, _)) = a.subset_insertion(ins) else { continue };
                if !a.in_place(ins, src) {
                    continue;
                }
                let ssa = a.ssa();
                let is_empty = |v| ssa.value(v).defining::<tensor::EmptyOp>().is_some();
                let cfg = Traversal { follow_equivalent_only: true, always_include_leaves: false, follow_same_type_or_casts_only: true, ..Traversal::default() };
                let mut visited = Vec::new();
                let empties = a.find_reverse(ctx, (ins, src), &is_empty, cfg, Some(&mut visited));
                let needed = h.subset_extraction_values(&a, ins);
                // （`tensor.empty`，用处，候选插入点）
                let mut found = Vec::new();
                for v in empties {
                    let Some(e) = ssa.value(v).defining_op() else { continue };
                    let Some(&(user, idx)) = visited.iter().find(|&&(o, i)| ssa.op(o).operands()[i] == v) else { continue };
                    // 候选插入点：`tensor.empty` 处，或各个要用到的值定义之后
                    let mut candidates = alloc::vec![e];
                    for &n in &needed {
                        match ssa.value(n).def() {
                            Def::Arg(blk, _) => candidates.extend(ssa.block(blk).first_op()),
                            Def::Result(d, _) => candidates.extend(ssa.op(d).next()),
                            Def::Forward(_) => {}
                        }
                    }
                    found.push((e, user, idx, candidates));
                }
                (needed, found)
            };
            let mut plans: Vec<(OpId, usize, OpId, OpId, Vec<OpId>)> = Vec::new();
            for (e, user, idx, candidates) in empties {
                if let Some(p) = candidates.into_iter().find(|&p| valid_insertion(b.rw(), &needed, p, user)) {
                    plans.push((e, idx, user, p, Vec::new()));
                } else if let Some(moves) = (DefinitionMover { rw: b.rw() }).plan(&needed, user) {
                    // 找不到插入点：把要用到的值的定义挪到用处之前（上游 `moveValueDefinitions`）
                    plans.push((e, idx, user, user, moves));
                }
            }
            for (e, idx, user, at, moves) in plans {
                for m in moves {
                    b.rw().move_before(m, user);
                }
                let Some(mut replacement) = h.build_subset_extraction(ins, &mut b, at) else { continue };
                if b.ssa().value(replacement).defining_op() == Some(e) {
                    continue;
                }
                let want_id = b.ssa().value(b.ssa().op(e).results()[0]).ty();
                let want = b.ssa().value(b.ssa().op(e).results()[0]).ty();
                if b.ssa().value(replacement).ty() != want {
                    if ctx.elem(b.ssa().value(replacement).ty()) != ctx.elem(want) {
                        continue;
                    }
                    let after = match b.ssa().value(replacement).def() {
                        Def::Result(d, _) => At::After(d),
                        Def::Arg(blk, _) => At::Start(blk),
                        Def::Forward(_) => continue,
                    };
                    let c = b.rw().create_at(&tensor::CastOp { source: replacement, dest: want_id, ..Default::default() }, after);
                    replacement = b.ssa().op(c).results()[0];
                }
                b.rw().set_operand(user, idx, replacement);
            }
        }
        Ok(())
    }
}

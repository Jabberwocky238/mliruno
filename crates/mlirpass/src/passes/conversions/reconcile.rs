//! `ReconcileUnrealizedCasts`：消掉转换留下的 `builtin.unrealized_conversion_cast`（对应 MLIR 的
//! `-reconcile-unrealized-casts`，算法同 `reconcileUnrealizedCasts`）。
//!
//! 1. 每个转换沿着它的输入往回走转换链（上一个转换的输出正好是这一个的输入），走到某个转换的输入类型与它的结果
//!    类型相同时，它的使用改用那些输入；
//! 2. 有非转换使用者的转换是活的，活转换的输入转换也是活的；
//! 3. 其余转换全部删掉。活的留下（同 MLIR：这里不报错，留给之后的翻译）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split`]）。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{OpId, Ty};
use mlircontext::StaticSingleAssignment;

use super::Split;
use crate::{Pass, PassRewriter, PassError};

/// 消掉 `builtin.unrealized_conversion_cast`
#[derive(Debug, Default, Clone, Copy)]
pub struct ReconcileUnrealizedCasts;

impl ReconcileUnrealizedCasts {
    pub fn new() -> Self {
        Self
    }
}

const NAME: &str = "builtin.unrealized_conversion_cast";

impl<E: Executor + Sync> Pass<E> for ReconcileUnrealizedCasts {
    fn name(&self) -> &str {
        "reconcile-unrealized-casts"
    }

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let name = Pass::<E>::name(self);
        Split::run(exec, name, rw, op, &|rw: &mut PassRewriter<'_, '_>, root: OpId, skip: &[OpId]| {
            Self::work(rw, root, skip);
            Ok(())
        })
    }
}

impl ReconcileUnrealizedCasts {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的转换
    fn work(rw: &mut PassRewriter<'_, '_>, root: OpId, skip: &[OpId]) {
        let casts: Vec<OpId> = Split::ops_within(rw.ssa(), root, skip).into_iter().filter(|&o| rw.ssa().op(o).name() == NAME).collect();
        let is_cast = |ssa: &StaticSingleAssignment<'_>, o: OpId| ssa.op(o).exists() && ssa.op(o).name() == NAME;
        // 1. 沿转换链找类型对得上的输入
        for &c in casts.iter().rev() {
            let results: Vec<Ty> = rw.ssa().op(c).results().iter().map(|&v| rw.ssa().value(v).ty()).collect();
            let mut next = Some(c);
            while let Some(n) = next {
                let inputs = rw.ssa().op(n).operands().to_vec();
                if inputs.len() == results.len() && inputs.iter().zip(&results).all(|(&v, t)| rw.ssa().value(v).ty() == *t) {
                    if inputs.iter().any(|&v| rw.ssa().value(v).defining_op() == Some(c)) {
                        break;
                    }
                    for (r, v) in rw.ssa().op(c).results().to_vec().into_iter().zip(inputs) {
                        rw.replace_all_uses(r, v);
                    }
                    break;
                }
                // 上一个转换：它的输出正好是这一个的输入
                next = inputs.first().and_then(|&v| rw.ssa().value(v).defining_op()).filter(|&d| is_cast(rw.ssa(), d) && rw.ssa().op(d).results() == &inputs[..]);
            }
        }
        // 2. 标活
        let mut live: Vec<OpId> = Vec::new();
        for &c in &casts {
            if live.contains(&c) {
                continue;
            }
            let has_other_user = rw.ssa().op(c).results().iter().any(|&r| rw.ssa().value(r).uses().iter().any(|u| !is_cast(rw.ssa(), u.op)));
            if !has_other_user {
                continue;
            }
            let mut stack = alloc::vec![c];
            while let Some(o) = stack.pop() {
                if live.contains(&o) {
                    continue;
                }
                live.push(o);
                for &v in rw.ssa().op(o).operands() {
                    if let Some(d) = rw.ssa().value(v).defining_op()
                        && is_cast(rw.ssa(), d)
                    {
                        stack.push(d);
                    }
                }
            }
        }
        // 3. 其余删掉（先删没有使用的，直到删完）
        let mut dead: Vec<OpId> = casts.into_iter().filter(|c| !live.contains(c)).collect();
        while !dead.is_empty() {
            let before = dead.len();
            dead.retain(|&c| {
                if rw.ssa().op(c).results().iter().any(|&r| rw.ssa().value(r).has_uses()) {
                    return true;
                }
                rw.erase(c);
                false
            });
            // 剩下的都还被（活的）别的 op 用着：SSA 里转换之间不会成环，不会走到这里
            if dead.len() == before {
                break;
            }
        }
    }
}

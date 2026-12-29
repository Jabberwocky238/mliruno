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

use functable::MultiThreadExecutor;
use mlircontext::{OpId, Ty, TypeData};
use StaticSingleAssignment;

use super::Split;
use crate::{Pass, PassCx, PassError};

/// 消掉 `builtin.unrealized_conversion_cast`
#[derive(Debug, Default, Clone, Copy)]
pub struct ReconcileUnrealizedCasts;

impl ReconcileUnrealizedCasts {
    pub fn new() -> Self {
        Self
    }
}

const NAME: &str = "builtin.unrealized_conversion_cast";

impl Pass for ReconcileUnrealizedCasts {
    fn name(&self) -> &str {
        "reconcile-unrealized-casts"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]| {
            Self::work(ssa, root, skip);
            Ok(())
        })
    }
}

impl ReconcileUnrealizedCasts {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的转换
    fn work(ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) {
        let casts: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).name() == NAME).collect();
        let is_cast = |ssa: &StaticSingleAssignment<'_>, o: OpId| ssa.op(o).exists() && ssa.op(o).name() == NAME;
        // 1. 沿转换链找类型对得上的输入
        for &c in casts.iter().rev() {
            let results: Vec<Ty> = ssa.op(c).results().iter().map(|&v| IntoStatic::into_static(ssa.value(v).ty().clone())).collect();
            let mut next = Some(c);
            while let Some(n) = next {
                let inputs = ssa.op(n).operands().to_vec();
                if inputs.len() == results.len() && inputs.iter().zip(&results).all(|(&v, t)| ssa.value(v).ty() == t) {
                    if inputs.iter().any(|&v| ssa.value(v).defining_op() == Some(c)) {
                        break;
                    }
                    for (r, v) in ssa.op(c).results().to_vec().into_iter().zip(inputs) {
                        ssa.value_mut(r).replace_all_uses(v);
                    }
                    break;
                }
                // 上一个转换：它的输出正好是这一个的输入
                next = inputs.first().and_then(|&v| ssa.value(v).defining_op()).filter(|&d| is_cast(ssa, d) && ssa.op(d).results() == &inputs[..]);
            }
        }
        // 2. 标活
        let mut live: Vec<OpId> = Vec::new();
        for &c in &casts {
            if live.contains(&c) {
                continue;
            }
            let has_other_user = ssa.op(c).results().iter().any(|&r| ssa.value(r).uses().iter().any(|u| !is_cast(ssa, u.op)));
            if !has_other_user {
                continue;
            }
            let mut stack = alloc::vec![c];
            while let Some(o) = stack.pop() {
                if live.contains(&o) {
                    continue;
                }
                live.push(o);
                for &v in ssa.op(o).operands() {
                    if let Some(d) = ssa.value(v).defining_op()
                        && is_cast(ssa, d)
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
                if ssa.op(c).results().iter().any(|&r| ssa.value(r).has_uses()) {
                    return true;
                }
                ssa.op_mut(c).erase();
                false
            });
            // 剩下的都还被（活的）别的 op 用着：SSA 里转换之间不会成环，不会走到这里
            if dead.len() == before {
                break;
            }
        }
    }
}

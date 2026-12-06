//! `ReconcileUnrealizedCasts`：消掉转换留下的 `builtin.unrealized_conversion_cast`（对应 MLIR 的
//! `-reconcile-unrealized-casts`）。
//!
//! 反复做到不再变化：没人用的转换删掉；`B = cast(A)` 后紧跟 `A' = cast(B)` 且 `A'` 的类型与 `A` 相同时，`A'` 的使用
//! 改用 `A`。最后还剩转换（两边的类型确实不同）就报错：说明有转换没做完。

use alloc::string::ToString;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::{Exec, SsaCfg};

use super::Split;
use crate::{Pass, PassCx, PassError};

/// 消掉成对的 `builtin.unrealized_conversion_cast`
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| Self::work(name, ssa, root, skip))
    }
}

impl ReconcileUnrealizedCasts {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的转换反复消到不再变化，还剩就报错
    fn work(pass: &str, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let mut changed = true;
        while changed {
            changed = false;
            let casts: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o) == NAME).collect();
            for c in casts {
                if !ssa.contains(c) {
                    continue;
                }
                changed |= Self::fold_users(ssa, c);
                if ssa.results(c).iter().all(|&r| !ssa.has_uses(r)) {
                    ssa.erase(c);
                    changed = true;
                }
            }
        }
        if let Some(c) = Split::ops_within(ssa, root, skip).into_iter().find(|&o| ssa.name(o) == NAME) {
            let cast = ssa.get::<UnrealizedConversionCast>(c);
            let what = cast.map_or_else(alloc::string::String::new, |c| {
                let from: Vec<_> = c.inputs.iter().map(|&v| ssa.value_type(v).to_string()).collect();
                let to: Vec<_> = c.outputs.iter().map(alloc::string::ToString::to_string).collect();
                alloc::format!("（{} → {}）", from.join(", "), to.join(", "))
            });
            return Err(PassError::new(pass, alloc::format!("还剩消不掉的 {NAME}{what}")));
        }
        Ok(())
    }
}

impl ReconcileUnrealizedCasts {
    /// `c` 的使用者里，把结果原样转回 `c` 输入类型的转换换成 `c` 的输入
    fn fold_users(ssa: &mut SsaCfg<'_>, c: OpId) -> bool {
        let inputs = ssa.operands(c).to_vec();
        let outputs = ssa.results(c).to_vec();
        let in_types: Vec<_> = inputs.iter().map(|&v| ssa.value_type(v).clone()).collect();
        let users: Vec<OpId> = outputs.iter().flat_map(|&r| ssa.uses(r).iter().map(|u| u.op)).collect();
        let mut changed = false;
        for u in users {
            if u == c || !ssa.contains(u) || ssa.name(u) != NAME || ssa.operands(u) != &outputs[..] {
                continue;
            }
            let back: Vec<_> = ssa.results(u).iter().map(|&v| ssa.value_type(v).clone()).collect();
            if back != in_types {
                continue;
            }
            ssa.replace_op(u, &inputs);
            changed = true;
        }
        changed
    }
}

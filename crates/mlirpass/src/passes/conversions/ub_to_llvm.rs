//! `UbToLlvm`：ub 方言 → llvm 方言（对应 MLIR 的 `-convert-ub-to-llvm`）：`ub.poison` → `llvm.mlir.poison`（类型按
//! [`LlvmTypes`] 转），`ub.unreachable` → `llvm.unreachable`。任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlirformat::dialects::{llvm, ub};
use StaticSingleAssignment;

use super::{Cast, Lowering, LlvmTypes};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// ub → llvm
pub struct UbToLlvm {
    lowering: Lowering,
}

impl Default for UbToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default())
    }
}

impl UbToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        let mut rules = RuleTable::new();
        rules.add(Poison(types)).add(Unreachable);
        Self { lowering: Lowering::partial(rules, &["ub"]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl Pass for UbToLlvm {
    fn name(&self) -> &str {
        "convert-ub-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// ub.poison → llvm.mlir.poison
struct Poison(LlvmTypes);

impl<'a> Rule<'a> for Poison {
    type Root = ub::PoisonOp;

    fn rewrite(&self, r: &ub::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        Cast::replace_with(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result))), ..Default::default() })
    }
}

/// ub.unreachable → llvm.unreachable
struct Unreachable;

impl<'a> Rule<'a> for Unreachable {
    type Root = ub::UnreachableOp;

    fn rewrite(&self, _: &ub::UnreachableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&llvm::UnreachableOp::default(), op);
        rw.replace(op, &[]);
        true
    }
}

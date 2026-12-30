//! nvvm 方言的规范化规则（MLIR `NVVMDialect.cpp`）。

use mlircontext::OpId;
use mlirformat::dialects::{llvm, nvvm};

use super::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ConvertFsubToFnegFadd);
}

/// `nvvm.subf a, b` → `nvvm.addf a, (llvm.fneg b)`（舍入、饱和、ftz 照搬）
struct ConvertFsubToFnegFadd;

impl<'a> Rule<'a> for ConvertFsubToFnegFadd {
    type Root = nvvm::SubFOp;

    fn rewrite(&self, r: &nvvm::SubFOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.rhs).ty();
        let neg = rw.create_value(&llvm::FNegOp { operand: r.rhs, res: ty, ..Default::default() }, op);
        let add = nvvm::AddFOp { lhs: r.lhs, rhs: neg, rnd: r.rnd, sat: r.sat, ftz: r.ftz, res: r.res, ..Default::default() };
        rw.replace_with(op, &add)
    }
}

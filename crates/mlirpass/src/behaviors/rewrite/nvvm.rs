//! nvvm 方言的规范化规则（MLIR `NVVMDialect.cpp`）。

use mlircontext::OpId;
use mlirformat::dialects::{llvm, nvvm};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ConvertFsubToFnegFadd);
}

/// `nvvm.subf a, b` → `nvvm.addf a, (llvm.fneg b)`（舍入、饱和、ftz 照搬）
struct ConvertFsubToFnegFadd;

impl<'a> Rule<'a> for ConvertFsubToFnegFadd {
    type Root = nvvm::SubFOp;

    fn rewrite(&self, r: &nvvm::SubFOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.rhs).ty().owned();
        let h_res = rw.ssa().interners().legacy_ty(&ty);
        let neg = rw.create_value(&llvm::FNegOp { operand: r.rhs, res: h_res, ..Default::default() }, op);
        let add = nvvm::AddFOp { lhs: r.lhs, rhs: neg, rnd: r.rnd.clone(), sat: r.sat.clone(), ftz: r.ftz.clone(), res: r.res.clone(), ..Default::default() };
        rw.replace_with(op, &add)
    }
}

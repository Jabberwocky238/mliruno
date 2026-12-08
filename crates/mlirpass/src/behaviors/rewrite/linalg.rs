//! linalg 方言的规范化规则（MLIR `LinalgOps.cpp`）：
//!
//! - `linalg.copy` 输入就是输出时：缓冲区语义下删掉，张量语义下换成输入（`EraseSelfCopy`）。

use mlircontext::OpId;
use mlirformat::dialects::linalg::{self, NamedStructured};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(EraseSelfCopy);
}

struct EraseSelfCopy;

impl<'a> Rule<'a> for EraseSelfCopy {
    type Root = linalg::Copy;

    fn rewrite(&self, r: &linalg::Copy, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (inputs, outputs, tensors) = {
            let p = r.parts(rw.ssa());
            (p.inputs.to_vec(), p.outputs.to_vec(), !p.result_tensors.is_empty())
        };
        if inputs != outputs {
            return false;
        }
        if tensors {
            rw.replace(op, &inputs);
        } else {
            rw.erase(op);
        }
        true
    }
}

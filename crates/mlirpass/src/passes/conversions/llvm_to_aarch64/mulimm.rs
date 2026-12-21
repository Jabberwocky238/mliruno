//! 乘常量拆成移位加减（[`MulImm::of`]：2 的幂、2 的幂 ± 1、1 - 2 的幂），同 LLVM 的 `decomposeMulByConstant`。
//!
//! `mul` 的规则（优先级高于公共的整数二元运算、排在 `umull` 之后）只认右边是常量、拆得开的；其余交给公共规则。

use crate::behaviors::{fused_mul, wide_result, AnyExt, HighBits, ISelExp};
use mlircontext::OpId;
use mlirformat::dialects::llvm;

use crate::behaviors::ISel;
use super::emit::{Emit, MulImm};
use crate::{Rewriter, Rule, RuleTable};

/// 公共选指令辅助函数的目标参数
type A64<'r, 's, 'a> = Emit<'r, 's, 'a>;

struct MulByConst {
    x: ISelExp,
}

impl<'a> Rule<'a> for MulByConst {
    type Root = llvm::MulOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 只被同块一个 `add` / `sub` 用：留给乘加合成（公共规则）
        if fused_mul(rw, op, true).is_some() || wide_result::<A64>(rw, op) {
            return false;
        }
        let Some(w) = A64::width_of(rw.ssa().value(r.lhs).ty()).filter(|&w| w > 1) else { return false };
        // 高位不定义的约定：32 位及更窄的在 32 位里算；更宽、不满 64 位的算完补符号扩展
        let w32 = AnyExt::anyext(w);
        let mut e = Emit::new(rw, op, self.x);
        let Some(m) = e.const_int(r.rhs).and_then(|c| MulImm::of(c, if w32 { 32 } else { 64 })) else { return false };
        let Some(a) = e.get(r.lhs) else { return false };
        let v = if w32 { e.w32().mul_imm(a, m) } else { e.mul_imm(a, m) };
        let v = if !w32 && w < 64 { e.sext(v, w) } else { v };
        e.replace(op, &[v]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable, x: ISelExp) {
    t.add(MulByConst { x });
}

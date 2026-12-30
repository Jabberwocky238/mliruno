//! x86-64 的 [`ISelTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。
//!
//! 标志不进寄存器分配：读标志的 `cmov` / `setcc` 与产生它的 `cmp` / `test` 之间只放 `mov`（不改标志）。

use mlircontext::OpId;

use crate::behaviors::{ISelTarget, ReduceKind, VecOp};
use super::emit::Emit;
use crate::RuleRewriter;

/// x86-64
#[derive(Clone, Copy)]
pub(crate) struct X86;

impl ISelTarget for X86 {
    /// SSE2 的 xmm（x86-64 的基线）
    const VECTOR_BITS: u32 = 128;
    /// SSE2 的 xmm0–xmm15
    const VECTOR_REGS: u32 = 16;

    /// 与 `vec.rs` 的规则对应：`i8` 乘与移位、变量移位、`i64` 的比较 / 最值 / 算术右移没有；
    /// 16 / 8 位道的洗牌逐道做（不值得）；整数 ⇄ 浮点（道宽不同）还没做
    fn vector_op(op: VecOp, lane: u32, float: bool) -> bool {
        // 整数 ⇄ 浮点：浮点一边是整向量（32 / 64 位道），整数道 8 / 16 / 32（窄的先 punpckl 加宽、或转换后 pack 截断）；
        // SSE2 没有 32 位无符号与 64 位整数的转换（vec.rs 的 int_to_fp / fp_to_int）
        if let VecOp::IToF { signed, from: n } | VecOp::FToI { signed, to: n } = op {
            return float && matches!(lane, 32 | 64) && matches!(n, 8 | 16 | 32) && (signed || n < 32);
        }
        if float {
            return matches!(lane, 32 | 64)
                && matches!(op, VecOp::Load | VecOp::Store | VecOp::Splat | VecOp::Insert | VecOp::Extract | VecOp::FCmp | VecOp::Select | VecOp::Shuffle | VecOp::FAdd | VecOp::FSub | VecOp::FMul | VecOp::FDiv | VecOp::FNeg);
        }
        match (op, lane) {
            (_, l) if !matches!(l, 8 | 16 | 32 | 64) => false,
            (VecOp::Load | VecOp::Store | VecOp::Splat | VecOp::Insert | VecOp::Extract | VecOp::Add | VecOp::Sub | VecOp::And | VecOp::Or | VecOp::Xor | VecOp::Select, _) => true,
            (VecOp::Mul | VecOp::Shl | VecOp::LShr, l) => l > 8,
            (VecOp::AShr, l) => l == 16 || l == 32,
            (VecOp::ICmp | VecOp::SMax | VecOp::SMin | VecOp::UMax | VecOp::UMin, l) => l < 64,
            (VecOp::Shuffle, l) => l >= 32,
            // 短向量（窄的一边）逐级 punpckl / pack
            (VecOp::ZExt | VecOp::SExt | VecOp::Trunc, l) => l < 64,
            // 两两折半：i8 乘、i64 最值没有指令
            (VecOp::Reduce(ReduceKind::Mul), l) => l > 8,
            (VecOp::Reduce(ReduceKind::SMax | ReduceKind::SMin | ReduceKind::UMax | ReduceKind::UMin), l) => l < 64,
            (VecOp::Reduce(_), _) => true,
            // pmovmskb / movmskps / movmskpd（vec.rs 的 mask_bits）
            (VecOp::MaskBits, _) => true,
            _ => false,
        }
    }

    type E<'r, 's, 'a>
        = Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(&self, rw: &'r mut RuleRewriter<'s, 'a>, at: OpId) -> Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's,
    {
        Emit::new(rw, at)
    }

}

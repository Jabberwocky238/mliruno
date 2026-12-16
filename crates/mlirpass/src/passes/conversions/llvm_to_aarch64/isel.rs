//! AArch64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。

use crate::behaviors::IselExp;
use mlircontext::OpId;

use crate::behaviors::{IselTarget, VecOp};
use super::emit::Emit;
use crate::Rewriter;

/// AArch64
#[derive(Clone, Copy)]
pub(crate) struct Aarch64 {
    /// 试验开关（建 pass 时读的）
    pub(super) x: IselExp,
}

impl IselTarget for Aarch64 {
    /// NEON 的 q 寄存器
    const VECTOR_BITS: u32 = 128;

    /// 与 `vec.rs` 的规则对应：`i64` 乘拆成标量（不值得）；f32 ⇄ f64 只做两道
    fn vector_op(op: VecOp, lane: u32, float: bool) -> bool {
        // 整数 ⇄ 浮点：浮点一边是整向量（32 / 64 位道），整数道不比它宽（窄的先 ushll / sshll 加宽、或转换后 xtn 截断）
        if let VecOp::IToF { from: n, .. } | VecOp::FToI { to: n, .. } = op {
            return float && matches!(lane, 32 | 64) && matches!(n, 8 | 16 | 32 | 64) && n <= lane;
        }
        // f32 ⇄ f64：`lane` 是窄的一边（32），短向量 `fcvtl` / `fcvtn`（vec.rs 的 VFpExt / VFpTrunc）
        if float && matches!(op, VecOp::FPExt | VecOp::FPTrunc) {
            return lane == 32;
        }
        if float {
            return matches!(lane, 32 | 64)
                && matches!(op, VecOp::Load | VecOp::Store | VecOp::Splat | VecOp::Insert | VecOp::Extract | VecOp::FCmp | VecOp::Select | VecOp::Shuffle | VecOp::FAdd | VecOp::FSub | VecOp::FMul | VecOp::FDiv | VecOp::FNeg);
        }
        if !matches!(lane, 8 | 16 | 32 | 64) {
            return false;
        }
        match op {
            VecOp::Mul => lane < 64,
            // umull{2} / smull{2}（加上累加即 umlal / smlal），窄的一边道宽 8 / 16 / 32（vec.rs 的 VMulWiden）
            VecOp::MulWide { .. } => lane < 64,
            // rev16 / rev32 / rev64（vec.rs 的 VByteSwap）
            VecOp::ByteSwap => lane > 8,
            // 短向量（窄的一边）逐级 ushll / sshll / xtn
            VecOp::ZExt | VecOp::SExt | VecOp::Trunc => lane < 64,
            // 没有 movemask 的等价单指令
            VecOp::MaskBits => false,
            VecOp::FCmp | VecOp::FAdd | VecOp::FSub | VecOp::FMul | VecOp::FDiv | VecOp::FNeg => false,
            _ => true,
        }
    }

    type E<'r, 's, 'a>
        = Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(&self, rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's,
    {
        Emit::new(rw, at, self.x)
    }

}

//! 漏斗移位（`llvm.intr.fshl` / `fshr`）的 aarch64 专门指令；规则在 `conversions/isel/rotate.rs`。
//!
//! - 常量位移都化成右移 s 位，`fshr(a, b, s) = (a:b) >> s` 的低 w 位：64 位用 `extr`（相同操作数即 `ror #k`）；
//!   更窄的（值按约定符号扩展在 x 里）把 b 移到高位拼成 `a : b << (64 - w)` 再 `extr`，补符号扩展；
//! - 32 位用 `extr w` / `ror w` 一条（结果零扩展，非 loose 时补 `sxtw`）；
//! - 64 / 32 位相同操作数的可变位移用 `rorv`（左移先取负）。

use mlircontext::ValueId;
use mlirformat::dialects::aarch64;

use crate::behaviors::{Funnel, ISel as _};
use super::emit::{Emit, XV};

/// 32 位通用寄存器（结果）
const WV: aarch64::Gpr = aarch64::Gpr { wide: false, num: None };

impl Emit<'_, '_, '_> {
    /// 见 [`ISel::funnel`](crate::behaviors::ISel::funnel)
    pub(super) fn funnel_fast(&mut self, f: &Funnel) -> Option<ValueId> {
        let (w, x, y) = (f.w, f.x, f.y);
        match f.k {
            Some(k) => {
                let s = if f.left { w - k } else { k };
                if w == 64 {
                    return Some(self.v(&aarch64::Extr { rn: x, rm: y, rd: XV, lsb: s as u8, ..Default::default() }));
                }
                if w == 32 {
                    // 32 位 `extr w`（相同操作数即 `ror w`）：一条，结果零扩展，需要时再补符号扩展
                    let r = self.v(&aarch64::Extr { rn: x, rm: y, rd: WV, lsb: s as u8, ..Default::default() });
                    return Some(if f.loose { r } else { self.sext(r, w) });
                }
                let lo = self.shl(y, (64 - w) as u8);
                let r = self.v(&aarch64::Extr { rn: x, rm: lo, rd: XV, lsb: (64 - w + s) as u8, ..Default::default() });
                Some(if f.loose { r } else { self.sext(r, w) })
            }
            None if f.same && w == 64 => {
                let amt = if f.left { self.neg(f.n) } else { f.n };
                Some(self.v(&aarch64::Rorv { rn: x, rm: amt, rd: XV, ..Default::default() }))
            }
            None if f.same && w == 32 => {
                // `rorv w` 只看位移的低 5 位，左移取负同 64 位
                let amt = if f.left { self.neg(f.n) } else { f.n };
                let r = self.v(&aarch64::Rorv { rn: x, rm: amt, rd: WV, ..Default::default() });
                Some(if f.loose { r } else { self.sext(r, w) })
            }
            None => None,
        }
    }
}

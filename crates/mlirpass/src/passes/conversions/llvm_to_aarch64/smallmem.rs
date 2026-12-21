//! 不到 8 字节的常量长度 `memcpy` / `memmove` / `memset` 就地展开成窄读写（`ldrb` / `ldrh` / `ldr w`），同 LLVM 的
//! memcpy 展开：1 / 2 / 4 字节一次，3 字节两个 2 字节、5..=7 字节两个 4 字节，第二个从 `n - 宽度` 处读写、与第一个重叠。
//! 复制全部先读再全部写（重叠的 memmove 也对）。8 字节起的按字宽展开在公共规则里。

use crate::behaviors::ISelExp;
use alloc::vec::Vec;
use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm;

use crate::behaviors::ISel as _;
use super::emit::Emit;
use crate::consts::ConstQuery as _;

/// 公共选指令辅助函数的目标参数
type A64<'r, 's, 'a> = Emit<'r, 's, 'a>;
use crate::{Rewriter, Rule, RuleTable};

/// 常量长度、非 volatile、不到 8 字节：（每次的字节数，各次的偏移）
fn small(rw: &Rewriter<'_, '_>, len: ValueId, volatile: &Attribute<'_>) -> Option<(u8, Vec<i32>)> {
    let n = rw.ssa().const_int(len).and_then(mlircontext::ApInt::as_u64)?;
    if n == 0 || n >= 8 || volatile.as_bool() != Some(false) {
        return None;
    }
    let w: u8 = match n {
        1 => 1,
        2 | 3 => 2,
        _ => 4,
    };
    let offs = if n == u64::from(w) { alloc::vec![0] } else { alloc::vec![0, (n - u64::from(w)) as i32] };
    Some((w, offs))
}

/// 小复制：替换 `op`；不是小常量返回 `false`、不改 IR
fn copy(rw: &mut Rewriter<'_, '_>, op: OpId, x: ISelExp, dst: ValueId, src: ValueId, len: ValueId, volatile: &Attribute<'_>) -> bool {
    let Some((w, offs)) = small(rw, len, volatile) else { return false };
    let Some(k) = A64::narrow_kind(w) else { return false };
    let mut e = Emit::new(rw, op, x);
    let (Some(src), Some(dst)) = (e.get(src), e.get(dst)) else { return false };
    let mut words = Vec::with_capacity(offs.len());
    for &o in &offs {
        let a = e.addr_imm(src, o);
        words.push(e.load(k, &a, false));
    }
    for (&o, v) in offs.iter().zip(words) {
        let a = e.addr_imm(dst, o);
        e.store(k, &a, v);
    }
    e.rw().erase(op);
    true
}

struct Memcpy {
    x: ISelExp,
}

impl<'a> Rule<'a> for Memcpy {
    type Root = llvm::MemcpyOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        copy(rw, op, self.x, r.dst, r.src, r.len, &r.is_volatile)
    }
}

struct Memmove {
    x: ISelExp,
}

impl<'a> Rule<'a> for Memmove {
    type Root = llvm::MemmoveOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        copy(rw, op, self.x, r.dst, r.src, r.len, &r.is_volatile)
    }
}

/// 常量字节的小 memset：窄写只用低 `w` 字节，常量也按 `w` 字节（不出 64 位立即数）
struct Memset {
    x: ISelExp,
}

impl<'a> Rule<'a> for Memset {
    type Root = llvm::MemsetOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::MemsetOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((w, offs)) = small(rw, r.len, &r.is_volatile) else { return false };
        let Some(k) = A64::narrow_kind(w) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(b) = e.const_int(r.val) else { return false };
        let Some(dst) = e.get(r.dst) else { return false };
        let byte = (b as u64) & 0xff;
        let pattern = (0..8).fold(0u64, |acc, _| (acc << 8) | byte);
        let v = e.li(((1u64 << (8 * u32::from(w))) - 1 & pattern) as i64);
        for o in offs {
            let a = e.addr_imm(dst, o);
            e.store(k, &a, v);
        }
        e.rw().erase(op);
        true
    }
}

pub(super) fn register(t: &mut RuleTable, x: ISelExp) {
    t.add(Memcpy { x }).add(Memmove { x }).add(Memset { x });
}

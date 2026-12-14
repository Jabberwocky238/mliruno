//! x86-64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。
//!
//! 标志不进寄存器分配：读标志的 `cmov` / `setcc` 与产生它的 `cmp` / `test` 之间只放 `mov`（不改标志）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::llvm::ICmpPredicate;
use mlirformat::dialects::x86::{self, Size};

use super::super::isel::{Isel, IselTarget, Ret};
use super::ctrl::emit_call;
use super::emit::{CC_B, CC_E, CC_NE, Class, Emit, XV, at, phys};
use super::int::int_cond;
use crate::Rewriter;

/// x86-64
pub(super) struct X86;

impl IselTarget for X86 {
    type E<'r, 's, 'a>
        = Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's,
    {
        Emit::new(rw, at)
    }

    fn width_of(t: &Type<'_>) -> Option<u32> {
        Class::of(t).and_then(Class::width)
    }
}

impl<'s, 'a> Isel<'s, 'a> for Emit<'_, 's, 'a> {
    const EQ: u8 = CC_E;
    const NE: u8 = CC_NE;
    const LO: u8 = CC_B;

    fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    fn get(&mut self, v: ValueId) -> Option<ValueId> {
        Emit::get(self, v)
    }

    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)> {
        Emit::pair(self, v)
    }

    fn const_wide(&self, v: ValueId) -> Option<i128> {
        Emit::const_wide(self, v)
    }

    fn zero(&mut self) -> ValueId {
        Emit::li(self, 0)
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::add(self, a, b)
    }

    fn add_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        Emit::add_imm(self, a, k)
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::sub(self, a, b)
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::and(self, a, b)
    }

    fn and_imm(&mut self, a: ValueId, k: u64) -> ValueId {
        Emit::and_imm(self, a, k as i64)
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::or(self, a, b)
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::xor(self, a, b)
    }

    fn not(&mut self, a: ValueId) -> ValueId {
        Emit::not(self, a)
    }

    fn neg(&mut self, a: ValueId) -> ValueId {
        Emit::neg(self, a)
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::mul(self, a, b)
    }

    /// `mul`（rdx:rax）的 rdx
    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let rax = self.mv_to(a, phys(0));
        let m = self.op(&x86::MulR64 { src1: b, rax, rax_out: phys(0), rdx_out: phys(2), ..Default::default() });
        let h = self.rw.ssa().op(m).result(1);
        self.mv_to(h, XV)
    }

    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let m = Emit::mul(self, a, b);
        Emit::add(self, c, m)
    }

    fn shl(&mut self, a: ValueId, n: u8) -> ValueId {
        Emit::shl(self, a, n)
    }

    fn lshr(&mut self, a: ValueId, n: u8) -> ValueId {
        Emit::shr(self, a, n)
    }

    fn ashr(&mut self, a: ValueId, n: u8) -> ValueId {
        Emit::sar(self, a, n)
    }

    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 0, a, s)
    }

    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 1, a, s)
    }

    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 2, a, s)
    }

    fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        Emit::sext(self, a, w)
    }

    fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        Emit::zext(self, a, w)
    }

    fn clz(&mut self, a: ValueId) -> ValueId {
        super::intr::clz(self, a)
    }

    fn ctz(&mut self, a: ValueId) -> ValueId {
        super::intr::ctz(self, a)
    }

    fn reverse(&mut self, _: ValueId, _: bool) -> Option<ValueId> {
        None
    }

    fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::cmp(self, a, b)
    }

    fn test(&mut self, a: ValueId) -> ValueId {
        Emit::test(self, a)
    }

    fn setcc(&mut self, flags: ValueId, cc: u8) -> ValueId {
        Emit::setcc(self, flags, cc)
    }

    fn select(&mut self, flags: ValueId, cc: u8, t: ValueId, f: ValueId) -> ValueId {
        self.cmov(flags, cc, t, f)
    }

    fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
        int_cond(p, w)
    }

    fn load64(&mut self, addr: ValueId, off: i32) -> ValueId {
        self.v(&x86::MovRm { base: Some(addr), addr: at(off.into()), rd: XV, ..Default::default() })
    }

    fn store64(&mut self, addr: ValueId, off: i32, v: ValueId) {
        self.op(&x86::MovMr { base: Some(addr), addr: at(off.into()), src: v, size: Size::Q, ..Default::default() });
    }

    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>> {
        let rets: Vec<Class> = rets.iter().map(|r| match r {
            Ret::X64 => Class::X(64),
            Ret::F32 => Class::F32,
            Ret::F64 => Class::F64,
        }).collect();
        emit_call(self, Ok(name), args, None, &rets)
    }
}

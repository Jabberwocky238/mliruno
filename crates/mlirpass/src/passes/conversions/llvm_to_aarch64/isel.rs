//! AArch64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, Cond, GprX};
use mlirformat::dialects::llvm::ICmpPredicate;

use super::super::isel::{Isel, IselTarget, Ret};
use super::ctrl::{Conv, emit_call};
use super::emit::{Class, Emit, XV};
use super::int::int_cond;
use crate::Rewriter;

/// AArch64
pub(super) struct Aarch64;

impl IselTarget for Aarch64 {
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
    const EQ: u8 = 0;
    const NE: u8 = 1;
    const LO: u8 = 3;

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
        Emit::zero(self)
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
        Emit::and_imm(self, a, k)
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::or(self, a, b)
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::xor(self, a, b)
    }

    fn not(&mut self, a: ValueId) -> ValueId {
        let ones = Emit::li(self, -1);
        Emit::xor(self, a, ones)
    }

    fn neg(&mut self, a: ValueId) -> ValueId {
        Emit::neg(self, a)
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::mul(self, a, b)
    }

    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::Umulh { rn: a, rm: b, rd: GprX::default(), ..Default::default() })
    }

    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        self.v(&aarch64::Madd { rn: a, rm: b, ra: c, rd: XV, ..Default::default() })
    }

    fn shl(&mut self, a: ValueId, n: u8) -> ValueId {
        self.lsl(a, n)
    }

    fn lshr(&mut self, a: ValueId, n: u8) -> ValueId {
        self.lsr(a, n)
    }

    fn ashr(&mut self, a: ValueId, n: u8) -> ValueId {
        self.asr(a, n)
    }

    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        self.v(&aarch64::Lslv { rn: a, rm: s, rd: XV, ..Default::default() })
    }

    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        self.v(&aarch64::Lsrv { rn: a, rm: s, rd: XV, ..Default::default() })
    }

    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        self.v(&aarch64::Asrv { rn: a, rm: s, rd: XV, ..Default::default() })
    }

    fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        Emit::sext(self, a, w)
    }

    fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        Emit::zext(self, a, w)
    }

    fn clz(&mut self, a: ValueId) -> ValueId {
        self.v(&aarch64::Clz { rn: a, rd: XV, ..Default::default() })
    }

    /// `rbit` + `clz`
    fn ctz(&mut self, a: ValueId) -> ValueId {
        let r = self.v(&aarch64::Rbit { rn: a, rd: XV, ..Default::default() });
        self.v(&aarch64::Clz { rn: r, rd: XV, ..Default::default() })
    }

    /// `rev` / `rbit`
    fn reverse(&mut self, a: ValueId, bytes: bool) -> Option<ValueId> {
        Some(if bytes {
            self.v(&aarch64::Rev { rn: a, rd: XV, ..Default::default() })
        } else {
            self.v(&aarch64::Rbit { rn: a, rd: XV, ..Default::default() })
        })
    }

    fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId {
        Emit::cmp(self, a, b)
    }

    fn test(&mut self, a: ValueId) -> ValueId {
        let z = Emit::zero(self);
        Emit::cmp(self, a, z)
    }

    fn setcc(&mut self, flags: ValueId, cc: u8) -> ValueId {
        self.cset(flags, cc)
    }

    fn select(&mut self, flags: ValueId, cc: u8, t: ValueId, f: ValueId) -> ValueId {
        self.v(&aarch64::Csel { rn: t, rm: f, flags, rd: XV, cond: Cond(cc), ..Default::default() })
    }

    fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
        int_cond(p, w)
    }

    fn load64(&mut self, addr: ValueId, off: i32) -> ValueId {
        let rt = aarch64::DataReg::Gpr(XV);
        self.v(&aarch64::Ldr { rt, rn: addr, offset: aarch64::Lo12::Imm(off.into()), unscaled: false })
    }

    fn store64(&mut self, addr: ValueId, off: i32, v: ValueId) {
        let kind = aarch64::DataKind::X;
        self.op(&aarch64::Str { data: v, kind, rn: addr, offset: aarch64::Lo12::Imm(off.into()), unscaled: false });
    }

    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>> {
        let rets: Vec<Class> = rets.iter().map(|r| match r {
            Ret::X64 => Class::X(64),
            Ret::F32 => Class::F32,
            Ret::F64 => Class::F64,
        }).collect();
        emit_call(self, Ok(name), args, &Conv::default(), &rets)
    }
}

//! 选指令的公共层（SPEC 12.17.4-1）：与目标无关的选指令规则写一次，按目标 trait [`IselTarget`] 泛型；
//! 各目标（`llvm_to_x86`、`llvm_to_aarch64`、`llvm_to_riscv`）只实现"具体发哪条指令"（[`Isel`]）。
//!
//! - [`IselTarget`]：目标的标记类型，给出它的发射器类型（[`Isel`] 的实现，即各目标的 `Emit`）；
//! - [`Isel`]：发射器能做的基本运算：取值 / 取一对值、常量、整数运算、移位、比较与条件码、条件选择、取数存数、
//!   调库函数。条件码是目标自己的编号（`u8`），由 [`Isel::int_cond`] 与几个常量给出；
//! - [`FIsel`]：浮点标量的基本指令（[`float`] 的规则用）；
//! - 规则（如 [`wide`] 的 `i128` 拆分）是 `Rule<T: IselTarget>`，目标在自己的 `register` 里登记 `wide::register::<目标>`。
//!
//! 标志位约定：读标志的 [`Isel::select`] / [`Isel::setcc`] 紧跟在产生它的 [`Isel::cmp`] / [`Isel::test`] 之后，
//! 中间只放不改标志的 op（x86 的移位、`xor` 清零都改标志），公共规则按这个次序写。

mod ctrl;
mod float;
mod int;
mod intr;
mod rotate;
mod wide;

use core::marker::PhantomData;

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::ICmpPredicate;

use crate::Rewriter;

pub(super) use ctrl::{Dest, Test, register as register_ctrl};
pub(super) use float::{FBin, FCond, FIsel, fcmp_flags, fcmp_single, register as register_float};
pub(in crate::passes) use float::float_bits;
pub(super) use int::{fused_into_branch, icmp, low_bits_only, low_bits_or_zext, register as register_int};
pub(super) use intr::{register as register_intr, swap_bits};
pub(super) use rotate::{Funnel, register as register_rotate};
pub(super) use wide::register as register_wide;

/// 目标 `T` 的一条规则（`K` 区分规则种类）
struct R<T, K>(PhantomData<fn() -> (T, K)>);

impl<T, K> R<T, K> {
    const fn new() -> Self {
        Self(PhantomData)
    }
}

/// 调库函数时结果放在哪类寄存器
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ret {
    /// 64 位通用寄存器
    X64,
    F32,
    F64,
}

/// 选指令的目标：标记类型
pub(super) trait IselTarget: 'static {
    /// 发射器：在某个 op 之前生成目标指令
    type E<'r, 's, 'a>: Isel<'s, 'a>
    where
        's: 'r,
        'a: 's;

    /// 在 `at` 之前生成指令的发射器
    fn emit<'r, 's, 'a>(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self::E<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    /// 结果只被只看低位的使用者用到时不补符号扩展（见 [`low_bits_only`]）
    const LOOSE: bool;

    /// 放在通用寄存器里的整数 / 指针的位宽；其余为 `None`
    fn width_of(t: &Type<'_>) -> Option<u32> {
        <Self::E<'static, 'static, 'static> as Isel<'static, 'static>>::width_of(t)
    }

    /// 在 `at` 处无条件跳到 `dest`；`fall` 时 `dest` 是布局上的下一块（落空）
    fn jump(rw: &mut Rewriter<'_, '_>, dest: Dest, fall: bool, at: At);
    /// 在块末尾 `at` 处按 `test`（`negate` 时取反）跳到 `dest`，否则落空到 `fall`
    fn cond_jump(rw: &mut Rewriter<'_, '_>, test: Test, negate: bool, dest: Dest, fall: Dest, at: At);
    /// 在 `at` 处比较 `v` 与 `rhs`（寄存器或放得进立即数的常量），返回标志
    fn cmp_at(rw: &mut Rewriter<'_, '_>, v: ValueId, rhs: Result<ValueId, i64>, at: At) -> ValueId;
}

/// 发射器：目标的基本指令（浮点的在 [`FIsel`]）
pub(super) trait Isel<'s, 'a>: FIsel<'s, 'a> {
    /// 相等 / 不等 / 无符号小于 的条件码
    const EQ: u8;
    const NE: u8;
    const LO: u8;

    fn rw(&mut self) -> &mut Rewriter<'s, 'a>;

    /// 物理寄存器里的值拷进虚拟寄存器（块参数要虚拟寄存器）；已是虚拟寄存器的原样
    fn to_virt(&mut self, x: ValueId) -> ValueId;
    /// `cond_br` 按寄存器 `c` 非零跳转的条件
    fn branch_test(&mut self, c: ValueId) -> Test {
        Test::Flags(self.test(c), Self::NE)
    }

    /// 放在通用寄存器里的整数 / 指针的位宽；其余为 `None`
    fn width_of(t: &Type<'_>) -> Option<u32>;
    /// 值 `v` 的 [`Isel::width_of`]
    fn value_width(&self, v: ValueId) -> Option<u32>;
    /// 放得进加减 / 比较的立即数
    fn imm_arith(k: i64) -> bool;
    /// 放得进与 / 或 / 异或的立即数
    fn imm_logic(k: i64) -> bool;

    /// 值 `v` 在寄存器里的样子（还没转换的值经类型转换取回）
    fn get(&mut self, v: ValueId) -> Option<ValueId>;
    /// `i128` 值的（低半，高半）
    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)>;
    /// `v` 是整数常量时的值
    fn const_wide(&self, v: ValueId) -> Option<i128>;
    /// `v` 是整数常量时按其位宽规范化后的值
    fn const_int(&self, v: ValueId) -> Option<i64>;
    /// `v` 已经是零扩展的（如零扩展的取数），`zext` 不用再扩展
    fn zero_extended(&mut self, _: ValueId) -> bool {
        false
    }

    fn li(&mut self, k: i64) -> ValueId;

    /// 0（aarch64 是零寄存器，x86 是 `xor`，会改标志）
    fn zero(&mut self) -> ValueId;
    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn add_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn and_imm(&mut self, a: ValueId, k: u64) -> ValueId;
    fn or_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn xor_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// 按位取反
    fn not(&mut self, a: ValueId) -> ValueId;
    fn neg(&mut self, a: ValueId) -> ValueId;
    /// 64 位乘的低 64 位
    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// 64 位无符号乘的高 64 位
    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// `a * b + c`（低 64 位）
    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId;
    /// `c - a * b`（低 64 位）
    fn mul_sub(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let m = self.mul(a, b);
        self.sub(c, m)
    }
    /// 64 位除法（`signed` 有符号），`rem` 取余数否则取商
    fn divrem(&mut self, signed: bool, rem: bool, a: ValueId, b: ValueId) -> ValueId;
    /// 常量移位（0..64）
    fn shl(&mut self, a: ValueId, n: u8) -> ValueId;
    fn lshr(&mut self, a: ValueId, n: u8) -> ValueId;
    fn ashr(&mut self, a: ValueId, n: u8) -> ValueId;
    /// 变量移位（移位量只看低 6 位）
    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    /// 低 `w` 位符号 / 零扩展到 64 位
    fn sext(&mut self, a: ValueId, w: u32) -> ValueId;
    fn zext(&mut self, a: ValueId, w: u32) -> ValueId;
    /// 64 位前导零 / 尾随零个数（0 时为 64）
    fn clz(&mut self, a: ValueId) -> ValueId;
    fn ctz(&mut self, a: ValueId) -> ValueId;
    /// 已知不为 0 的 `a` 的尾随零个数（x86 省掉为 0 时的修正）
    fn ctz_nonzero(&mut self, a: ValueId) -> ValueId {
        self.ctz(a)
    }
    /// 漏斗移位里目标有专门指令的情形；没有时为 `None`（见 `rotate.rs`）
    fn funnel(&mut self, _f: &Funnel) -> Option<ValueId> {
        None
    }
    /// 按字节（`bytes`）/ 按位翻转；目标没有对应指令时为 `None`
    fn reverse(&mut self, a: ValueId, bytes: bool) -> Option<ValueId>;

    /// 比较 `a`、`b`，结果是标志
    fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn cmp_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    /// 与 0 比较
    fn test(&mut self, a: ValueId) -> ValueId;
    /// 条件成立为 1，否则 0
    fn setcc(&mut self, flags: ValueId, cc: u8) -> ValueId;
    /// 条件成立取 `t`，否则 `f`
    fn select(&mut self, flags: ValueId, cc: u8, t: ValueId, f: ValueId) -> ValueId;
    /// 64 位整数比较谓词的条件码
    fn cc(p: ICmpPredicate) -> u8;
    /// 整数比较谓词（操作数 `w` 位）的条件码
    fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
        Self::cc(if w == 1 { int::bool_signed(p) } else { p })
    }

    /// 取 / 存 `addr + off` 处的 64 位
    fn load64(&mut self, addr: ValueId, off: i32) -> ValueId;
    fn store64(&mut self, addr: ValueId, off: i32, v: ValueId);

    /// 调库函数 `name`，结果放在 `rets` 类的寄存器里
    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>>;
}

/// `i128`
pub(super) fn is_wide(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width: 128, .. })
}

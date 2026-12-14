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
mod intr;
mod rotate;
mod wide;

use core::marker::PhantomData;




pub(super) use ctrl::register as register_ctrl;
pub(super) use float::{fcmp_flags, fcmp_single, register as register_float};
pub(in crate::passes) use float::float_bits;
pub(super) use crate::behaviors::{Dest, FBin, FCond, FIsel, Funnel, Isel, IselTarget, Ret, Test, fused_into_branch, icmp, is_wide, low_bits_only, register_int};
pub(super) use intr::{register as register_intr, swap_bits};
pub(super) use rotate::register as register_rotate;
pub(super) use wide::register as register_wide;

/// 目标 `T` 的一条规则（`K` 区分规则种类）
struct R<T, K>(PhantomData<fn() -> (T, K)>);

impl<T, K> R<T, K> {
    const fn new() -> Self {
        Self(PhantomData)
    }
}


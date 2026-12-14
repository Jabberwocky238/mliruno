//! `ArithToRiscv`：arith / index / cf / func / memref → riscv 方言的选指令，不经 llvm 方言（SPEC 6.5「目标即方言」）。
//! 两种目标：RV64GC + LP64D（[`ArithToRiscv::rv64`]）与 RV32IMAFDC + ilp32d（[`ArithToRiscv::rv32`]）。结果同
//! [`super::LlvmToRiscv`]：虚拟寄存器（`!riscv.x` / `!riscv.f`）上的 riscv op，不做寄存器分配、栈帧。
//!
//! 选指令的部件与 `LlvmToRiscv` 共用（`llvm_to_riscv` 里与源方言无关的函数）：值的约定、调用约定、比较合进
//! 条件跳转都一样。`index` 与 XLEN 等宽；步长静态的 memref 是一个寄存器（元素 0 的地址，见 `memref.rs`）；
//! 两倍 XLEN 宽的整数（RV32 的 `i64`）放一对寄存器（`wide.rs`）；向量、动态步长的 memref 不做。scf 先经 `convert-scf-to-cf`。
//!
//! 做法（跑在模块或单个 `func.func` 上）：
//! 1. 每个有函数体的 `func.func`（任务拆分同 [`Split`]，按函数并行）：块参数按调用约定换成物理寄存器 / 虚拟
//!    寄存器；入口块里静态大小的 `memref.alloca` 放进帧里；对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加），常量最后做；还剩源方言的 op 就报错。
//! 2. 函数头：签名换成入口块参数的类型、没有结果（返回值走 `a0` / `fa0`）；没有函数体的声明删掉（调用按符号
//!    名）。只跑在单个函数上时不删声明。
//! 3. [`ReconcileUnrealizedCasts`] 消掉成对的转换；再删掉结果没人用、也没有副作用的 riscv 指令。
//!
//! 各类 op 的规则见各文件：`int.rs`（arith / index 的整数）、`float.rs`（arith 的浮点）、`memref.rs`、`ctrl.rs`（cf、func）。

mod ctrl;
mod float;
mod int;
mod memref;
mod wide;

use crate::passes::RvXlen;
use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{FunctionType, IntoStatic, OpId, Type};
use mlirformat::dialects::{arith, func, index};
use mlirformat::dialects::riscv;
use mlirformat::{Exec, SsaCfg};

use super::instruction_select::{apply_rounds, dead_code};
use super::llvm_to_riscv::{Conv, Float, block_args, const_pool, removable};
use super::{ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// arith / index / cf / func → riscv 选指令（XLEN 是类型参数 `X`）
pub struct ArithToRiscv<X = riscv::Rv64> {
    rules: RuleTable,
    behaviors: Behaviors,
    cc: Conv<X>,
}

impl Default for ArithToRiscv<riscv::Rv64> {
    /// RV64
    fn default() -> Self {
        Self::rv64()
    }
}

impl ArithToRiscv<riscv::Rv64> {
    /// RV64GC，LP64D
    pub fn rv64() -> Self {
        Self::rv64_with(Float::Double)
    }

    /// RV64GC，浮点调用约定 `float`（lp64 / lp64f / lp64d）
    pub fn rv64_with(float: Float) -> Self {
        Self::with_conv(Conv::new(float))
    }
}

impl ArithToRiscv<riscv::Rv32> {
    /// RV32IMAFDC，ilp32d（`index` 为 32 位，`i64` 放在一对寄存器里）
    pub fn rv32() -> Self {
        Self::rv32_with(Float::Double)
    }

    /// RV32IMAFDC，浮点调用约定 `float`（ilp32 / ilp32f / ilp32d）
    pub fn rv32_with(float: Float) -> Self {
        Self::with_conv(Conv::new(float))
    }
}

impl<X: RvXlen> ArithToRiscv<X> {
    fn with_conv(cc: Conv<X>) -> Self {
        let mut rules = RuleTable::new();
        // 整数二元运算：公共的 Select（与 llvm op 同一套）
        super::llvm_to_riscv::register_arith_int(&mut rules, cc);
        int::register::<X>(&mut rules);
        float::register::<X>(&mut rules);
        memref::register::<X>(&mut rules);
        wide::register(&mut rules, cc);
        ctrl::register(&mut rules, cc);
        Self { rules, behaviors: Behaviors::upstream(), cc }
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }
}

impl<X: RvXlen> Pass for ArithToRiscv<X> {
    fn name(&self) -> &str {
        "convert-arith-to-riscv"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip, root == op))?;
        ReconcileUnrealizedCasts::new().run(cx, ssa, op, exec)?;
        dead_code(ssa, op, removable);
        Ok(())
    }
}

impl<X: RvXlen> ArithToRiscv<X> {
    /// 一个任务：`root` 是函数时做它的函数体，`outer`（就是 pass 的锚点）时连函数头一起做；否则做其中各函数
    /// （`skip` 里的函数体已做过）的函数体与函数头
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId], outer: bool) -> Result<(), PassError> {
        if ssa.op(root).get::<func::FuncOp>().is_some() {
            self.body(pass, cx, ssa, root)?;
            if outer {
                signature(ssa, root);
                const_pool(cx, ssa, root);
            }
            return Ok(());
        }
        let funcs: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).get::<func::FuncOp>().is_some()).collect();
        for f in funcs {
            if !skip.contains(&f) {
                self.body(pass, cx, ssa, f)?;
            }
            if ssa.region(ssa.op(f).region(0)).blocks().is_empty() {
                ssa.op_mut(f).erase();
            } else {
                signature(ssa, f);
                const_pool(cx, ssa, f);
            }
        }
        Ok(())
    }

    /// 函数 `f` 的函数体
    fn body(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId) -> Result<(), PassError> {
        // 声明（没有函数体）
        if ssa.region(ssa.op(f).region(0)).blocks().is_empty() {
            return Ok(());
        }
        block_args(pass, cx, ssa, f, self.cc)?;
        // 帧对象（入口块里静态大小的 memref.alloca）先放好，见 [`memref::frame_objects`]
        {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            memref::frame_objects::<X>(&mut rw, f);
        }
        apply_rounds(cx, ssa, f, &self.rules, &self.behaviors, |ssa, o| {
            let o = ssa.op(o);
            if o.is::<arith::Constant>() || o.is::<index::ConstantOp>() || o.is::<index::BoolConstantOp>() { 2 } else { 0 }
        });
        if let Some(o) = Split::ops_within(ssa, f, &[]).into_iter().find(|&o| is_source(ssa.op(o).name())) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.op(o).name())).at(o));
        }
        Ok(())
    }
}

/// 本转换的源方言的 op
fn is_source(name: &str) -> bool {
    name != "memref.global" && ["arith.", "index.", "cf.", "memref.", "func.call", "func.return", "func.constant"].iter().any(|p| name.starts_with(p))
}

/// 函数头：签名换成入口块参数的类型、没有结果
fn signature(ssa: &mut SsaCfg<'_>, f: OpId) {
    let Some(&entry) = ssa.region(ssa.op(f).region(0)).blocks().first() else { return };
    let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
    let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    fo.function_type = Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }));
    // 同一个 op 换属性，不会失败
    let _ = ssa.op_mut(f).update(&fo);
}

#[cfg(test)]
mod test_lower;

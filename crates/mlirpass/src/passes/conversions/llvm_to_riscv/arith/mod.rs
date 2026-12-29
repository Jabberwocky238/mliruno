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

use mlircontext::{TypeData, OpId, Ty};
use mlirformat::dialects::{arith, func, index};
use mlirformat::dialects::riscv;
use mlircontext::StaticSingleAssignment;

use crate::passes::conversions::instruction_select::{InstructionSelect, SelectTarget};
use mlirformat::dialects::riscv::{FloatAbi, RiscvPsabi};

use super::{block_args, const_pool, removable};
use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

/// arith / index / cf / func → riscv 选指令（XLEN 是类型参数 `X`；公共遍历见 [`InstructionSelect`]）
pub type ArithToRiscv<X = riscv::Rv64> = InstructionSelect<ArithRiscvSelect<X>>;

/// arith → riscv 选指令的目标差异：调用约定（浮点约定、XLEN）
pub struct ArithRiscvSelect<X> {
    cc: RiscvPsabi<X>,
}

impl Default for InstructionSelect<ArithRiscvSelect<riscv::Rv64>> {
    /// RV64
    fn default() -> Self {
        Self::rv64()
    }
}

impl InstructionSelect<ArithRiscvSelect<riscv::Rv64>> {
    /// RV64GC，LP64D
    pub fn rv64() -> Self {
        Self::rv64_with(FloatAbi::Double)
    }

    /// RV64GC，浮点调用约定 `float`（lp64 / lp64f / lp64d）
    pub fn rv64_with(float: FloatAbi) -> Self {
        Self::with_conv(RiscvPsabi::new(float))
    }
}

impl InstructionSelect<ArithRiscvSelect<riscv::Rv32>> {
    /// RV32IMAFDC，ilp32d（`index` 为 32 位，`i64` 放在一对寄存器里）
    pub fn rv32() -> Self {
        Self::rv32_with(FloatAbi::Double)
    }

    /// RV32IMAFDC，浮点调用约定 `float`（ilp32 / ilp32f / ilp32d）
    pub fn rv32_with(float: FloatAbi) -> Self {
        Self::with_conv(RiscvPsabi::new(float))
    }
}

impl<X: RvXlen> InstructionSelect<ArithRiscvSelect<X>> {
    fn with_conv(cc: RiscvPsabi<X>) -> Self {
        let mut rules = RuleTable::new();
        // 整数二元运算：公共的 Select（与 llvm op 同一套）
        super::register_arith_int(&mut rules, cc);
        int::register::<X>(&mut rules);
        float::register::<X>(&mut rules);
        memref::register::<X>(&mut rules);
        wide::register(&mut rules, cc);
        ctrl::register(&mut rules, cc);
        Self::with_rules(ArithRiscvSelect { cc }, rules)
    }
}

impl<X: RvXlen> SelectTarget for ArithRiscvSelect<X> {
    fn name(&self) -> &str {
        "convert-arith-to-riscv"
    }

    /// 块参数按调用约定换成寄存器；帧对象（入口块里静态大小的 `memref.alloca`）先放好，见 [`memref::frame_objects`]
    fn prologue(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, behaviors: &Behaviors) -> Result<bool, PassError> {
        // 声明（没有函数体）
        if ssa.region(ssa.op(f).regions()[0]).blocks().is_empty() {
            return Ok(false);
        }
        block_args(pass, cx, ssa, f, self.cc)?;
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
        memref::frame_objects::<X>(&mut rw, f);
        Ok(true)
    }

    /// 常量最后
    fn round(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> u8 {
        let o = ssa.op(o);
        if o.is::<arith::Constant>() || o.is::<index::ConstantOp>() || o.is::<index::BoolConstantOp>() { 2 } else { 0 }
    }

    /// 源方言里没有要收尾删的 llvm op
    fn dead_llvm(&self, _name: &str) -> bool {
        false
    }

    fn removable(&self, name: &str) -> bool {
        removable(name)
    }

    fn is_func(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        ssa.op(o).is::<func::FuncOp>()
    }

    fn is_source(&self, name: &str) -> bool {
        is_source(name)
    }

    /// 函数头：签名换成入口块参数的类型、常量池；整个模块一起做时没有函数体的声明删掉（调用按符号名），只跑在单个函数上时不删
    fn header(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, single: bool) {
        if !single && ssa.region(ssa.op(f).regions()[0]).blocks().is_empty() {
            ssa.op_mut(f).erase();
            return;
        }
        signature(ssa, f);
        const_pool(cx, ssa, f);
    }

    /// 整个模块一起做（声明要在函数头里删）
    fn per_function(&self) -> bool {
        false
    }
}

/// 本转换的源方言的 op
fn is_source(name: &str) -> bool {
    name != "memref.global" && ["arith.", "index.", "cf.", "memref.", "func.call", "func.return", "func.constant"].iter().any(|p| name.starts_with(p))
}

/// 函数头：签名换成入口块参数的类型、没有结果
fn signature(ssa: &mut StaticSingleAssignment<'_>, f: OpId) {
    let ctx = &ssa.ctx().clone();
    let Some(&entry) = ssa.region(ssa.op(f).regions()[0]).blocks().first() else { return };
    let inputs: Vec<Ty> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone()).collect();
    let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    fo.function_type = ctx.ty(TypeData::Function { inputs: inputs.into(), results: Vec::new().into() });
    // 同一个 op 换属性，不会失败
    let _ = ssa.op_mut(f).update(&fo);
}

#[cfg(test)]
mod test_lower;

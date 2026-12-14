//! `LlvmToX86`：llvm 方言 → x86 方言（x86-64，SysV）的选指令，同 [`LlvmToAarch64`](super::LlvmToAarch64) 的做法：
//! 结果是虚拟寄存器（`!x86.r64` / `!x86.xmm`）上的 x86 op，不做寄存器分配、栈帧（见 `x86-regalloc`）。
//!
//! 做法（须跑在模块上）：
//! 1. 每个函数体（任务拆分同 [`Split`]，按函数并行）：
//!    - 入口块参数按调用约定换成物理寄存器（见 `ctrl.rs`），块开头拷到虚拟寄存器；其余块的参数换成虚拟寄存器类型。
//!      还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回 llvm 类型。
//!    - 对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加）；常量最后做：用完就没人用了的删掉。
//!      进入时的 `rsp` 用到时作入口块的物理寄存器参数（live-in）。
//!    - 入口块里常量大小的 `llvm.alloca` 先放进帧里（`rsp_in - 偏移`，见 [`mem::frame_objects`]）。
//!    - 还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`，声明删掉（见 [`header`]）。
//! 3. [`ReconcileUnrealizedCasts`] 消掉成对的转换；再删掉结果没人用、也没有副作用的 x86 指令。
//!
//! 值的约定、各类 op 的规则见各文件：`int.rs`（整数）、`mem.rs`（访存、地址）、`ctrl.rs`（控制流、调用约定）、
//! `float.rs`（浮点）、`isel.rs`（公共选指令规则 `conversions/isel/` 要的基本指令，`i128` 拆分在那里）、`intr.rs`（内建函数）、`atomic.rs`（原子读改写）、`vec.rs`（128 位向量）；`emit.rs` 是生成指令的小工具。

mod atomic;
mod ctrl;
mod emit;
mod float;
mod intr;
mod rotate;
mod mem;
mod vec;
mod isel;
pub(crate) use isel::X86;

use alloc::vec::Vec;

use mlircontext::{OpId, Type};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use self::emit::{Class, XV};
use super::llvm_lower::header;
use super::{Build, ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// llvm → x86-64 选指令
pub struct LlvmToX86 {
    rules: RuleTable,
    behaviors: Behaviors,
}

impl Default for LlvmToX86 {
    fn default() -> Self {
        Self::new()
    }
}

impl LlvmToX86 {
    /// 按 SysV x86-64（Linux 等）
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        crate::behaviors::register_int(&mut rules, isel::X86);
        mem::register(&mut rules);
        ctrl::register(&mut rules);
        crate::behaviors::register_float(&mut rules, isel::X86);
        crate::behaviors::register_intr(&mut rules, isel::X86);
        crate::behaviors::register_wide(&mut rules, isel::X86);
        intr::register(&mut rules);
        crate::behaviors::register_rotate(&mut rules, isel::X86);
        atomic::register(&mut rules);
        vec::register(&mut rules);
        Self { rules, behaviors: Behaviors::upstream() }
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }
}

impl Pass for LlvmToX86 {
    fn name(&self) -> &str {
        "convert-llvm-to-x86"
    }

    /// 各函数互不依赖：按函数跑时每个函数做完函数体、函数头（`llvm.func` 原位换成 `func.func`，声明删掉）与收尾，
    /// 与前后的按函数 pass 合成一组（见 [`Pass::per_function`]）
    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        if ssa.op(op).get::<llvm::LLVMFuncOp>().is_some() {
            return self.one(cx, ssa, op, exec);
        }
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip))?;
        ReconcileUnrealizedCasts::new().run(cx, ssa, op, exec)?;
        dead_code(ssa, op);
        Ok(())
    }
}

impl LlvmToX86 {
    /// 只做函数 `f`（按函数跑时）：函数体、函数头，再在换上的 `func.func` 上收尾；声明删掉后没有收尾
    fn one<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, f: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        self.body(name, cx, ssa, f).map_err(|e| e.or_at(f))?;
        let (block, prev, next) = (ssa.op(f).parent_block(), ssa.op(f).prev(), ssa.op(f).next());
        header(cx, ssa, f);
        // 函数头把新的 `func.func` 建在原位（原来的前一个之后）；那里是原来的后一个时，是删掉了的声明
        let at = match prev {
            Some(q) => ssa.op(q).next(),
            None => block.and_then(|b| ssa.block(b).first_op()),
        };
        if let Some(n) = at.filter(|&n| Some(n) != next) {
            ReconcileUnrealizedCasts::new().run(cx, ssa, n, exec)?;
            dead_code(ssa, n);
        }
        Ok(())
    }

    /// 一个任务：`root` 是函数时只做它的函数体（函数头留给外层）；否则做其中各函数（`skip` 里的函数体已做过）的
    /// 函数体与函数头
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        if ssa.op(root).get::<llvm::LLVMFuncOp>().is_some() {
            return self.body(pass, cx, ssa, root).map_err(|e| e.or_at(root));
        }
        let funcs: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).get::<llvm::LLVMFuncOp>().is_some()).collect();
        for f in funcs {
            if !skip.contains(&f) {
                self.body(pass, cx, ssa, f).map_err(|e| e.or_at(f))?;
            }
            header(cx, ssa, f);
        }
        Ok(())
    }

    /// 函数 `f` 的函数体
    fn body(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId) -> Result<(), PassError> {
        let region = ssa.op(f).region(0);
        super::llvm_lower::prepare(ssa, region);
        let blocks = ssa.region(region).blocks().to_vec();
        let Some((&entry, rest)) = blocks.split_first() else { return Ok(()) };
        let mut b = Build::new(ssa, cx.dialects());
        ctrl::entry_args(pass, &mut b, entry)?;
        for &blk in rest {
            for a in b.ssa.block(blk).args().to_vec() {
                let ty = b.ty(a);
                if let Some(c) = Class::of(&ty) {
                    b.retype_arg(a, c.virt());
                    continue;
                }
                if !emit::is_wide(&ty) {
                    return Err(PassError::new(pass, alloc::format!("块参数的类型 `{ty}` 放不进寄存器")));
                }
                // `i128`：低半用原参数，高半添在后面，拼回给还没转换的使用者
                let g: Type<'static> = XV.into();
                b.ssa.value_mut(a).set_ty(g.clone());
                let hi = b.ssa.block_mut(blk).add_arg(g, None);
                let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: alloc::vec![ty], ..Default::default() }, At::Start(blk));
                let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
                b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast);
            }
        }

        {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            mem::frame_objects(&mut rw, f);
        }

        // 先做常量以外的 op，常量最后（见模块文档）；标量常量的铺满（循环向量化这样铺移位量等）也算常量，
        // 使用者能按立即数选（向量移位的 `psrlq $3`），之后没人用了就删掉
        // 三轮：其余的 op；铺满（倒着做：`shufflevector` 没人用就删，它删了 `insertelement` 也没人用；还要用的铺满转换时
        // 下标、元素常量都还在）；最后是常量
        let ops = Split::ops_within(ssa, f, &[]);
        let (consts, others): (Vec<OpId>, Vec<OpId>) = ops.into_iter().partition(|&o| const_like(ssa, o));
        let (scalars, splats): (Vec<OpId>, Vec<OpId>) = consts.into_iter().partition(|&o| ssa.op(o).get::<llvm::ConstantOp>().is_some());
        for o in others {
            if ssa.op(o).exists() {
                let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
                self.rules.apply(o, &mut rw);
            }
        }
        for o in splats.into_iter().rev().chain(scalars) {
            if !ssa.op(o).exists() {
                continue;
            }
            if !ssa.value(ssa.op(o).result(0)).has_uses() {
                ssa.op_mut(o).erase();
                continue;
            }
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            self.rules.apply(o, &mut rw);
        }

        // 返回值 / 调用结果按字段拆开后，拼结构体的 `insertvalue` 链与它的起点没人用了
        loop {
            let dead: Vec<OpId> = Split::ops_within(ssa, f, &[])
                .into_iter()
                .filter(|&o| matches!(ssa.op(o).name(), "llvm.insertvalue" | "llvm.mlir.undef" | "llvm.mlir.poison"))
                .filter(|&o| ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses()))
                .collect();
            if dead.is_empty() {
                break;
            }
            for o in dead.into_iter().rev() {
                ssa.op_mut(o).erase();
            }
        }
        if let Some(o) = Split::ops_within(ssa, f, &[]).into_iter().find(|&o| ssa.op(o).name().starts_with("llvm.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.op(o).name())).at(o));
        }
        Ok(())
    }
}

/// 常量，或标量常量铺满各道：`insertelement(poison / undef / zero, 常量, 0)` 与以它为源、掩码全 0 的 `shufflevector`
fn const_like(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if op.get::<llvm::ConstantOp>().is_some() {
        return true;
    }
    let seed = |v: mlircontext::ValueId| -> bool {
        let Some(i) = ssa.value(v).defining::<llvm::InsertElementOp>() else { return false };
        let base = ssa.value(i.vector);
        (base.defining::<llvm::PoisonOp>().is_some() || base.defining::<llvm::UndefOp>().is_some() || base.defining::<llvm::ZeroOp>().is_some())
            && ssa.value(i.value).defining::<llvm::ConstantOp>().is_some()
            && ssa.value(i.position).defining::<llvm::ConstantOp>().is_some_and(|c| matches!(&c.value, mlircontext::Attribute::Int { lit, .. } if lit.trim() == "0"))
    };
    if op.get::<llvm::InsertElementOp>().is_some() {
        return seed(op.result(0));
    }
    op.get::<llvm::ShuffleVectorOp>().is_some_and(|s| {
        seed(s.v1) && matches!(&s.mask, mlircontext::Attribute::DenseArray { values, .. } if values.iter().all(|m| m.trim() == "0"))
    })
}

/// 有副作用的 x86 op（结果没人用也不能删）：调用、原子读改写、系统指令
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("x86.");
    n.starts_with("call") || n.starts_with("cmpxchg") || n.starts_with("xadd") || n.starts_with("xchg") || matches!(n, "syscall" | "int3" | "ud2" | "mfence" | "lfence" | "sfence" | "hlt")
}

/// 反复删掉 `root` 里结果都没人用、没有副作用的 x86 op，直到不再变化
fn dead_code(ssa: &mut SsaCfg<'_>, root: OpId) {
    loop {
        let dead: Vec<OpId> = Split::ops_within(ssa, root, &[])
            .into_iter()
            .filter(|&o| {
                let name = ssa.op(o).name();
                name.starts_with("x86.") && !has_effects(name) && !ssa.op(o).results().is_empty() && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses())
            })
            .collect();
        if dead.is_empty() {
            return;
        }
        for o in dead.into_iter().rev() {
            ssa.op_mut(o).erase();
        }
    }
}

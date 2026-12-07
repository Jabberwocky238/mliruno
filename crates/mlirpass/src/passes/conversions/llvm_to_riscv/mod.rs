//! `LlvmToRiscv`：llvm 方言 → riscv 方言（RV64GC，LP64D）的选指令，对应 LLVM 的 SelectionDAG 选指令到
//! `RISCVISelDAGToDAG` 为止：结果是虚拟寄存器（`!riscv.x` / `!riscv.f`）上的 riscv op，不做寄存器分配、栈帧。
//!
//! 做法（须跑在模块上）：
//! 1. 每个函数体（任务拆分同 [`Split`]，按函数并行）：
//!    - 入口块参数按调用约定换成物理寄存器（整数 / 指针依次 `a0`–`a7`，浮点 `fa0`–`fa7`），块开头拷到虚拟寄存器；
//!      其余块的参数换成虚拟寄存器类型。还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回 llvm 类型。
//!    - 对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加）；常量最后做：能折成立即数的用完就没人用了，删掉，
//!      其余的再 `li`。`x0`、`ra` 用到时作入口块的物理寄存器参数（live-in）。
//!    - 入口块里常量大小的 `llvm.alloca` 先放进帧里（`sp_in - 偏移`，见 [`mem::frame_objects`]）。
//!    - 还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`（签名 = 入口块参数类型，没有结果：返回值走 `a0` / `fa0`）；
//!    没有函数体的声明删掉（调用按符号名）。`llvm.mlir.global` 等留着。
//! 3. [`ReconcileUnrealizedCasts`] 消掉成对的转换；再删掉结果没人用、也没有副作用的 riscv 指令（折进立即数 /
//!    访存偏移后剩下的 `li`、`addi`）。
//!
//! 值的约定、各类 op 的规则见各文件：`int.rs`（整数）、`mem.rs`（访存、地址）、`ctrl.rs`（控制流、调用约定）、
//! `float.rs`（浮点）；`emit.rs` 是生成指令的小工具，`layout.rs` 是类型布局。

mod ctrl;
mod emit;
mod float;
mod int;
mod layout;
mod mem;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, FunctionType, IntoStatic, OpId, Type, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Lo12};
use mlirformat::dialects::{func, llvm};
use mlirformat::{At, Exec, SsaCfg};

use self::emit::Class;
use super::{Build, ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// llvm → riscv 选指令
pub struct LlvmToRiscv {
    rules: RuleTable,
    behaviors: Behaviors,
}

impl Default for LlvmToRiscv {
    fn default() -> Self {
        Self::new()
    }
}

impl LlvmToRiscv {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        int::register(&mut rules);
        mem::register(&mut rules);
        ctrl::register(&mut rules);
        float::register(&mut rules);
        Self { rules, behaviors: Behaviors::upstream() }
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }
}

impl Pass for LlvmToRiscv {
    fn name(&self) -> &str {
        "convert-llvm-to-riscv"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        if ssa.get::<llvm::LLVMFuncOp>(op).is_some() {
            return Err(PassError::new(self.name(), "须跑在模块上（要把 llvm.func 换成 func.func）"));
        }
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip))?;
        ReconcileUnrealizedCasts::new().run(cx, ssa, op, exec)?;
        dead_code(ssa, op);
        Ok(())
    }
}

impl LlvmToRiscv {
    /// 一个任务：`root` 是函数时只做它的函数体（函数头留给外层）；否则做其中各函数（`skip` 里的函数体已做过）的
    /// 函数体与函数头
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        if ssa.get::<llvm::LLVMFuncOp>(root).is_some() {
            return self.body(pass, cx, ssa, root);
        }
        let funcs: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.get::<llvm::LLVMFuncOp>(o).is_some()).collect();
        for f in funcs {
            if !skip.contains(&f) {
                self.body(pass, cx, ssa, f)?;
            }
            header(cx, ssa, f);
        }
        Ok(())
    }

    /// 函数 `f` 的函数体
    fn body(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId) -> Result<(), PassError> {
        let region = ssa.region(f, 0);
        let blocks = ssa.blocks(region).to_vec();
        let Some((&entry, rest)) = blocks.split_first() else { return Ok(()) };
        let mut b = Build::new(ssa, cx.dialects());
        entry_args(pass, &mut b, entry)?;
        for &blk in rest {
            for a in b.ssa.args(blk).to_vec() {
                let Some(c) = Class::of(b.ssa.value_type(a)) else {
                    return Err(PassError::new(pass, alloc::format!("块参数的类型 `{}` 放不进寄存器", b.ssa.value_type(a))));
                };
                b.retype_arg(a, c.virt());
            }
        }

        // 帧对象（入口块里常量大小的 alloca）先放好，见 [`mem::frame_objects`]
        {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            mem::frame_objects(&mut rw, f);
        }

        // 先做常量以外的 op，常量最后（见模块文档）
        let ops = Split::ops_within(ssa, f, &[]);
        let (consts, others): (Vec<OpId>, Vec<OpId>) = ops.into_iter().partition(|&o| ssa.get::<llvm::ConstantOp>(o).is_some());
        for o in others {
            if ssa.contains(o) {
                let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
                self.rules.apply(o, &mut rw);
            }
        }
        for o in consts {
            if !ssa.contains(o) {
                continue;
            }
            if !ssa.has_uses(ssa.result(o, 0)) {
                ssa.erase(o);
                continue;
            }
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            self.rules.apply(o, &mut rw);
        }

        // 返回值 / 调用结果按字段拆开后，拼结构体的 `insertvalue` 链与它的起点没人用了
        loop {
            let dead: Vec<OpId> = Split::ops_within(ssa, f, &[])
                .into_iter()
                .filter(|&o| matches!(ssa.name(o), "llvm.insertvalue" | "llvm.mlir.undef" | "llvm.mlir.poison"))
                .filter(|&o| ssa.results(o).iter().all(|&r| !ssa.has_uses(r)))
                .collect();
            if dead.is_empty() {
                break;
            }
            for o in dead.into_iter().rev() {
                ssa.erase(o);
            }
        }
        if let Some(o) = Split::ops_within(ssa, f, &[]).into_iter().find(|&o| ssa.name(o).starts_with("llvm.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }
}

/// 有副作用的 riscv op（结果没人用也不能删）：调用、原子、`lr` / `sc`
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("riscv.");
    matches!(n, "call" | "jal" | "jalr" | "ecall" | "ebreak") || n.starts_with("amo") || n.starts_with("lr_") || n.starts_with("sc_") || n.starts_with("csr")
}

/// 反复删掉 `root` 里结果都没人用、没有副作用的 riscv op，直到不再变化
fn dead_code(ssa: &mut SsaCfg<'_>, root: OpId) {
    loop {
        let dead: Vec<OpId> = Split::ops_within(ssa, root, &[])
            .into_iter()
            .filter(|&o| {
                let name = ssa.name(o);
                name.starts_with("riscv.") && !has_effects(name) && !ssa.results(o).is_empty() && ssa.results(o).iter().all(|&r| !ssa.has_uses(r))
            })
            .collect();
        if dead.is_empty() {
            return;
        }
        for o in dead.into_iter().rev() {
            ssa.erase(o);
        }
    }
}

/// 入口块参数按调用约定（[`ctrl::assign_args`]）换成物理寄存器，块开头拷到虚拟寄存器（再转回 llvm 类型给还没转换的
/// 使用者）；放在栈上的从进入时的 `sp` 起读出，参数删掉
fn entry_args(pass: &str, b: &mut Build<'_, '_>, entry: mlircontext::BlockId) -> Result<(), PassError> {
    let args = b.ssa.args(entry).to_vec();
    let mut classes = Vec::with_capacity(args.len());
    for &a in &args {
        let ty = b.ty(a);
        match Class::of(&ty) {
            Some(c) => classes.push(c),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器"))),
        }
    }
    let locs = ctrl::assign_args(&classes);
    // 寄存器里的：倒着插在块开头，拷贝的次序与参数一致
    for ((&a, &c), &l) in args.iter().zip(&classes).zip(&locs).rev() {
        let old = b.ty(a);
        let copy: ValueId = match l {
            ctrl::ArgLoc::X(n) => {
                b.ssa.set_value_type(a, Gpr::x(n).into());
                b.value(&riscv::Addi { rs1: a, imm: Lo12::Imm(0), ..Default::default() }, At::Start(entry))
            }
            ctrl::ArgLoc::F(n) => {
                b.ssa.set_value_type(a, Fpr::f(n).into());
                if c == Class::F64 {
                    b.value(&riscv::FsgnjD { rs1: a, rs2: a, rd: Fpr::default() }, At::Start(entry))
                } else {
                    b.value(&riscv::FsgnjS { rs1: a, rs2: a, rd: Fpr::default() }, At::Start(entry))
                }
            }
            ctrl::ArgLoc::FInX(n) => {
                b.ssa.set_value_type(a, Gpr::x(n).into());
                if c == Class::F64 {
                    b.value(&riscv::FmvDX { rs1: a, rd: Fpr::default(), ..Default::default() }, At::Start(entry))
                } else {
                    b.value(&riscv::FmvWX { rs1: a, rd: Fpr::default(), ..Default::default() }, At::Start(entry))
                }
            }
            ctrl::ArgLoc::Stack(_) => continue,
        };
        let copy_op = b.ssa.defining_op(copy).expect("刚建的拷贝");
        let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![copy], outputs: alloc::vec![old], ..Default::default() }, At::After(copy_op));
        b.ssa.replace_uses_if(a, back, |u| u.op != copy_op);
    }
    // 栈上的：进入时 `sp + 偏移`；读出后参数删掉
    if locs.iter().any(|l| matches!(l, ctrl::ArgLoc::Stack(_))) {
        let sp_ty: Type<'static> = Gpr::x(2).into();
        let sp = b.ssa.add_arg(entry, sp_ty, None);
        let at = match b.ssa.first_op(entry) {
            Some(o) => At::Before(o),
            None => At::End(entry),
        };
        for ((&a, &c), &l) in args.iter().zip(&classes).zip(&locs) {
            let ctrl::ArgLoc::Stack(off) = l else { continue };
            let old = b.ty(a);
            let offset = Lo12::Imm(off);
            let rd = Gpr::default();
            let v = match c {
                Class::X(w) if w > 32 => b.value(&riscv::Ld { rs1: sp, rd, offset }, at),
                Class::X(w) if w > 16 => b.value(&riscv::Lw { rs1: sp, rd, offset }, at),
                Class::X(w) if w > 8 => b.value(&riscv::Lh { rs1: sp, rd, offset }, at),
                Class::X(1) => b.value(&riscv::Lbu { rs1: sp, rd, offset }, at),
                Class::X(_) => b.value(&riscv::Lb { rs1: sp, rd, offset }, at),
                Class::F32 => b.value(&riscv::Flw { rs1: sp, rd: Fpr::default(), offset }, at),
                Class::F64 => b.value(&riscv::Fld { rs1: sp, rd: Fpr::default(), offset }, at),
            };
            let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![old], ..Default::default() }, at);
            b.ssa.replace_all_uses(a, back);
        }
        for (i, l) in locs.iter().enumerate().rev() {
            if matches!(l, ctrl::ArgLoc::Stack(_)) {
                b.ssa.erase_arg(entry, i);
            }
        }
    }
    Ok(())
}

/// 函数头：有函数体的 `llvm.func` → `func.func`（签名取入口块参数），声明删掉
fn header(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, op: OpId) {
    let Some(f) = ssa.get::<llvm::LLVMFuncOp>(op) else { return };
    let Some(&entry) = ssa.blocks(f.body).first() else {
        ssa.erase(op);
        return;
    };
    let inputs: Vec<Type<'static>> = ssa.args(entry).iter().map(|&a| ssa.value_type(a).clone().into_static()).collect();
    let sym_name = match &f.sym_name {
        Attribute::Str { lit, .. } => String::from(&**lit),
        _ => return,
    };
    // 模块内部的（`internal` / `private` 链接）记成 private
    let local = matches!(&f.linkage, Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("internal") || b.contains("private")));
    let mut b = Build::new(ssa, cx.dialects());
    let n = b.op(
        &func::FuncOp {
            sym_name,
            function_type: Type::Function(Box::new(FunctionType { inputs, results: Vec::new() })),
            sym_visibility: local.then(|| String::from("private")),
            ..Default::default()
        },
        At::Before(op),
    );
    let r = b.ssa.region(n, 0);
    b.ssa.splice_region(f.body, r, 0);
    b.ssa.erase(op);
}

#[cfg(test)]
mod test_lower;

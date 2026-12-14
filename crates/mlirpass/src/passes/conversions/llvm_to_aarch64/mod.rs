//! `LlvmToAarch64`：llvm 方言 → aarch64 方言（A64，AAPCS64）的选指令，同 [`LlvmToRiscv`](super::LlvmToRiscv) 的做法：
//! 结果是虚拟寄存器（`!aarch64.x` / `!aarch64.s` / `!aarch64.d`）上的 aarch64 op，不做寄存器分配、栈帧
//! （见 `aarch64-regalloc`）。
//!
//! 做法（须跑在模块上）：
//! 1. 每个函数体（任务拆分同 [`Split`]，按函数并行）：
//!    - 入口块参数按调用约定换成物理寄存器（整数 / 指针依次 `x0`–`x7`，浮点 `v0`–`v7`，其余在栈上），块开头拷到虚拟寄存器；
//!      其余块的参数换成虚拟寄存器类型。还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回 llvm 类型。
//!    - 对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加）；常量最后做：能折成立即数的用完就没人用了，删掉。
//!      进入时的 `sp`、零寄存器、`x30` 用到时作入口块的物理寄存器参数（live-in；编号 31 的两个的先后见 `emit.rs`）。
//!    - 入口块里常量大小的 `llvm.alloca` 先放进帧里（`sp_in - 偏移`，见 [`mem::frame_objects`]）。
//!    - 还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`，声明删掉（见 [`header`]）。
//! 3. [`ReconcileUnrealizedCasts`] 消掉成对的转换；再删掉结果没人用、也没有副作用的 aarch64 指令。
//!
//! 值的约定、各类 op 的规则见各文件：`int.rs`（整数）、`mem.rs`（访存、地址）、`ctrl.rs`（控制流、调用约定）、
//! `float.rs`（浮点）、`intr.rs`（内建函数）、`atomic.rs`（原子读改写）、`isel.rs`（公共选指令规则 `conversions/isel/` 要的基本指令，`i128` 拆分在那里）、`vec.rs`（128 位向量）、`asm.rs`（内联汇编）；`emit.rs` 是生成指令的小工具。

mod asm;
mod atomic;
mod ctrl;
mod emit;
mod float;
mod intr;
mod rotate;
mod mem;
mod vec;
mod isel;
pub(crate) use isel::Aarch64;

use alloc::vec::Vec;

use mlircontext::{OpId, Type};
use mlirformat::dialects::aarch64::{self, DataReg, FpSize, Gpr, Lo12};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use self::emit::{Class, R31, XV};
use super::llvm_lower::header;
use super::{Build, ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// llvm → aarch64 选指令
pub struct LlvmToAarch64 {
    rules: RuleTable,
    behaviors: Behaviors,
    /// 按 Apple arm64 的调用约定（macOS / iOS），否则按 AAPCS64（Linux 等）
    darwin: bool,
}

impl Default for LlvmToAarch64 {
    fn default() -> Self {
        Self::new()
    }
}

impl LlvmToAarch64 {
    /// 按 AAPCS64（Linux 等）
    pub fn new() -> Self {
        Self::with_abi(false)
    }

    /// 按 Apple arm64 的调用约定（macOS 本机运行、JIT 调宿主函数），与 AAPCS64 的不同见 `ctrl.rs` 开头
    pub fn darwin() -> Self {
        Self::with_abi(true)
    }

    fn with_abi(darwin: bool) -> Self {
        let mut rules = RuleTable::new();
        crate::behaviors::register_int::<isel::Aarch64>(&mut rules);
        mem::register(&mut rules);
        ctrl::register(&mut rules, darwin);
        crate::behaviors::register_float::<isel::Aarch64>(&mut rules);
        crate::behaviors::register_intr::<isel::Aarch64>(&mut rules);
        intr::register(&mut rules);
        crate::behaviors::register_rotate::<isel::Aarch64>(&mut rules);
        atomic::register(&mut rules);
        asm::register(&mut rules);
        crate::behaviors::register_wide::<isel::Aarch64>(&mut rules);
        vec::register(&mut rules);
        Self { rules, behaviors: Behaviors::upstream(), darwin }
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }
}

impl Pass for LlvmToAarch64 {
    fn name(&self) -> &str {
        "convert-llvm-to-aarch64"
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
        join_vectors(ssa, op);
        ReconcileUnrealizedCasts::new().run(cx, ssa, op, exec)?;
        dead_code(ssa, op);
        Ok(())
    }
}

impl LlvmToAarch64 {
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
            join_vectors(ssa, n);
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
        let attrs = b.ssa.op(f).get::<llvm::LLVMFuncOp>().and_then(|x| x.arg_attrs);
        entry_args(pass, &mut b, entry, attrs.as_ref(), self.darwin)?;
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

        // 先做常量以外的 op，常量最后（见模块文档）
        let ops = Split::ops_within(ssa, f, &[]);
        let (consts, others): (Vec<OpId>, Vec<OpId>) = ops.into_iter().partition(|&o| ssa.op(o).get::<llvm::ConstantOp>().is_some());
        for o in others {
            if ssa.op(o).exists() {
                let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
                self.rules.apply(o, &mut rw);
            }
        }
        for o in consts {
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

        // 返回值 / 调用结果按字段拆开后，拼结构体的 `insertvalue` 链与它的起点没人用了；加宽乘里只作中间值的 64 位洗牌也是
        loop {
            let dead: Vec<OpId> = Split::ops_within(ssa, f, &[])
                .into_iter()
                .filter(|&o| matches!(ssa.op(o).name(), "llvm.insertvalue" | "llvm.mlir.undef" | "llvm.mlir.poison" | "llvm.shufflevector"))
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

/// 有副作用的 aarch64 op（结果没人用也不能删）：调用、系统指令
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("aarch64.");
    matches!(n, "bl" | "blr" | "svc" | "hvc" | "smc" | "sys" | "sysl" | "msr" | "brk" | "hlt" | "udf")
}

/// 反复删掉 `root` 里结果都没人用、没有副作用的 aarch64 op，直到不再变化
/// 向量的成对转换 `!aarch64.v<排列>` → llvm 值 → `!aarch64.q` / `s` / `d`（结果的排列与使用者要的虚拟寄存器类型不同名；
/// 标量浮点是第 0 道）：
/// 都是同一个 128 位寄存器，直接接上；虚拟的 `w` → `x` 同样直接接上；余下的交给 [`ReconcileUnrealizedCasts`]
fn join_vectors(ssa: &mut SsaCfg<'_>, root: OpId) {
    let q = |t: &Type<'_>| aarch64::Fpr::try_from(t).is_ok_and(|f| f.size == FpSize::Q);
    for o in Split::ops_within(ssa, root, &[]) {
        let Some(c) = ssa.op(o).get::<UnrealizedConversionCast>() else { continue };
        let ([x], [out]) = (&c.inputs[..], ssa.op(o).results()) else { continue };
        let (x, out) = (*x, *out);
        let Some(first) = ssa.value(x).defining::<UnrealizedConversionCast>() else { continue };
        let [src] = first.inputs[..] else { continue };
        // 向量 ⇄ 标量浮点也是同一个寄存器：取出的第 0 道按读它的 op 的宽度读；写 `s` / `d` 的指令把高位清零，就是只有第 0 道的向量
        let fp = |t: &Type<'_>| aarch64::Fpr::try_from(t).is_ok();
        let (a, b) = (ssa.value(src).ty(), ssa.value(out).ty());
        // 虚拟的 w → x（零扩展的取数 `ldrb` / `ldrh` / `ldr w` 的结果在定义转换前就被当 x 取用了）：写 w 清零高 32 位，同一个寄存器
        let virt_gpr = |t: &Type<'_>, wide: bool| Gpr::try_from(t).is_ok_and(|g| g.wide == wide && g.num.is_none());
        if (fp(a) && fp(b) && (q(a) || q(b))) || (virt_gpr(a, false) && virt_gpr(b, true)) {
            ssa.value_mut(out).replace_all_uses(src);
        }
    }
}

fn dead_code(ssa: &mut SsaCfg<'_>, root: OpId) {
    loop {
        let dead: Vec<OpId> = Split::ops_within(ssa, root, &[])
            .into_iter()
            .filter(|&o| {
                let name = ssa.op(o).name();
                name.starts_with("aarch64.") && !has_effects(name) && !ssa.op(o).results().is_empty() && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses())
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

/// 入口块参数按调用约定（[`ctrl::assign_args`]）换成物理寄存器，块开头拷到虚拟寄存器（再转回 llvm 类型给还没转换的
/// 使用者）；`i128` 的高半添一个参数；放在栈上的从进入时的 `sp` 起读出，参数删掉。`attrs`：函数的 `arg_attrs`
fn entry_args(pass: &str, b: &mut Build<'_, '_>, entry: mlircontext::BlockId, attrs: Option<&mlircontext::Attribute<'_>>, darwin: bool) -> Result<(), PassError> {
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len());
    for &a in &args {
        let ty = b.ty(a);
        match Class::parts(&ty) {
            Some(cs) => classes.push(cs),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器"))),
        }
    }
    let locs = ctrl::assign_args(&classes, &ctrl::Conv::of_attrs(darwin, attrs, args.len()));
    let first = b.ssa.block(entry).first_op();
    let at = move || match first {
        Some(o) => At::Before(o),
        None => At::End(entry),
    };
    // 进入时的 sp：入口块此前还没有 `x<31>` 参数，这里添的就是第一个
    let mut sp = None;
    let mut gone = Vec::new();
    for (i, ((&a, cs), ls)) in args.iter().zip(&classes).zip(&locs).enumerate() {
        let old = b.ty(a);
        let mut vals = Vec::with_capacity(ls.len());
        let mut copies = Vec::with_capacity(ls.len());
        for (p, (&c, &l)) in cs.iter().zip(ls).enumerate() {
            let v = match l {
                ctrl::ArgLoc::X(n) | ctrl::ArgLoc::F(n) => {
                    let phys = ctrl::reg(c, n);
                    // 第一部分用原参数，其余的添新参数
                    let x = if p == 0 {
                        b.ssa.value_mut(a).set_ty(phys.into());
                        a
                    } else {
                        b.ssa.block_mut(entry).add_arg(phys.into(), None)
                    };
                    // AAPCS64 不保证窄整数的高位：按约定扩展（`i1` 取最低位），同时也就拷进了虚拟寄存器
                    let v = match (phys, c) {
                        (DataReg::Gpr(_), Class::X(1)) => b.value(&aarch64::AndImm { rn: x, rd: XV, imm: 1 }, at()),
                        (DataReg::Gpr(_), Class::X(w)) if w < 64 && !emit::ANYEXT => b.value(&aarch64::Sbfm { rn: x, rd: XV, immr: 0, imms: (w - 1) as u8 }, at()),
                        (DataReg::Gpr(_), _) => b.value(&aarch64::AddImm { rn: x, rd: XV, imm: Lo12::Imm(0), lsl12: false }, at()),
                        (DataReg::Fpr(f), _) if f.size == FpSize::Q => b.value(&aarch64::OrrV { rn: x, rm: x, rd: aarch64::VBytes::Q, ..Default::default() }, at()),
                        (DataReg::Fpr(f), _) => b.value(&aarch64::Fmov { rn: x, rd: emit::fv(f.size), ..Default::default() }, at()),
                    };
                    copies.push(b.ssa.value(v).defining_op().expect("刚建的拷贝"));
                    v
                }
                ctrl::ArgLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = *sp.get_or_insert_with(|| {
                        let sp_ty: Type<'static> = Gpr::x(R31).into();
                        b.ssa.block_mut(entry).add_arg(sp_ty, None)
                    });
                    let offset = Lo12::Imm(off);
                    let rt = DataReg::Gpr(XV);
                    let unscaled = false;
                    let w32 = DataReg::Gpr(Gpr { wide: false, num: None });
                    match c {
                        // 高位不定义的约定：零扩展取数（同 LLVM）
                        Class::X(w) if emit::ANYEXT && w <= 8 => b.value(&aarch64::Ldrb { rt: w32, rn: sp, offset, unscaled }, at()),
                        Class::X(w) if emit::ANYEXT && w <= 16 => b.value(&aarch64::Ldrh { rt: w32, rn: sp, offset, unscaled }, at()),
                        Class::X(w) if emit::ANYEXT && w <= 32 => b.value(&aarch64::Ldr { rt: w32, rn: sp, offset, unscaled }, at()),
                        Class::X(w) if w > 32 => b.value(&aarch64::Ldr { rt, rn: sp, offset, unscaled }, at()),
                        Class::X(w) if w > 16 => b.value(&aarch64::Ldrsw { rt, rn: sp, offset, unscaled }, at()),
                        Class::X(w) if w > 8 => b.value(&aarch64::Ldrsh { rt, rn: sp, offset, unscaled }, at()),
                        Class::X(_) => b.value(&aarch64::Ldrsb { rt, rn: sp, offset, unscaled }, at()),
                        Class::F32 | Class::F64 | Class::V { .. } => {
                            let size = c.fp_reg().expect("浮点");
                            b.value(&aarch64::Ldr { rt: DataReg::Fpr(aarch64::Fpr { size, num: None }), rn: sp, offset, unscaled }, at())
                        }
                    }
                }
            };
            vals.push(v);
        }
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: alloc::vec![old], ..Default::default() }, at());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(())
}


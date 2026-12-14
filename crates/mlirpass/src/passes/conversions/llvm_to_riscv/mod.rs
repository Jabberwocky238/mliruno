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

mod abi;
mod agg;
mod ctrl;
mod emit;
mod float;
mod int;
mod mem;
mod soft;
mod atomic;
mod intr;
mod isel;
mod overflow;
mod wide;

use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::dialects::memref::GlobalOp;
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12};
use mlirformat::{At, Cursor, Exec, SsaCfg};

pub use self::abi::FloatAbi;
pub(super) use self::abi::Conv;
pub(super) use self::emit::{Class, RV64};
pub(super) use self::emit::wide;
use self::float::F64_POOL;

// 与源方言无关的选指令部件，`arith_to_riscv` 共用
pub(super) use self::ctrl::{Fused, br, call, cond_branch, ret, switch};
pub(super) use self::abi::FloatAbi as Float;
pub(super) use self::wide::{
    Bit, Shift, add as wide_add, bitwise as wide_bitwise, constant as wide_constant, divide as wide_divide, extend as wide_extend, fp_to_int as wide_fp_to_int, icmp as wide_icmp,
    int_to_fp as wide_int_to_fp, mul as wide_mul, select as wide_select, shift as wide_shift, sub as wide_sub, truncate as wide_truncate,
};
pub(super) use self::emit::{Emit, RV32, fits12};
pub(super) use self::mem::frame_object;
pub(super) use self::float::{FBin, MinMax, bitcast, fbinary, fcmp, fconstant, fmin_max, fneg, fp_resize, fp_to_int, int_to_fp};
pub(super) use self::int::{Bin, binary, constant, extend, fused_into_branch, icmp, int_op, min_max_value, select, truncate};
use super::llvm_lower::{Ty, header};
use super::{Build, ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// llvm → riscv 选指令（XLEN 是类型参数 `X`：[`riscv::Rv64`] / [`riscv::Rv32`]）
pub struct LlvmToRiscv<X = riscv::Rv64> {
    rules: RuleTable,
    behaviors: Behaviors,
    cc: Conv<X>,
    fpu: soft::Fpu,
}

impl Default for LlvmToRiscv<riscv::Rv64> {
    fn default() -> Self {
        Self::new()
    }
}

impl LlvmToRiscv<riscv::Rv64> {
    /// RV64GC，LP64D
    pub fn new() -> Self {
        Self::rv64()
    }

    /// RV64GC，LP64D
    pub fn rv64() -> Self {
        Self::rv64_with(FloatAbi::Double)
    }

    /// RV64GC，浮点调用约定 `float`（lp64 / lp64f / lp64d）
    pub fn rv64_with(float: FloatAbi) -> Self {
        Self::with_conv(Conv::new(float))
    }
}

impl LlvmToRiscv<riscv::Rv32> {
    /// RV32IMAFDC，ilp32d（指针 32 位，`i64` 放在一对寄存器里）
    pub fn rv32() -> Self {
        Self::rv32_with(FloatAbi::Double)
    }

    /// RV32IMAFDC，浮点调用约定 `float`（ilp32 / ilp32f / ilp32d）
    pub fn rv32_with(float: FloatAbi) -> Self {
        Self::with_conv(Conv::new(float))
    }
}

impl<X: RvXlen> LlvmToRiscv<X> {
    fn with_conv(cc: Conv<X>) -> Self {
        let mut rules = RuleTable::new();
        // llvm 的整数运算、比较、扩展截断、常量：公共的 Select（`isel.rs`）
        crate::behaviors::register_int(&mut rules, isel::RiscvTarget::<X>::new(cc.float));
        int::register::<X>(&mut rules);
        overflow::register(&mut rules, cc);
        intr::register(&mut rules, cc);
        atomic::register::<X>(&mut rules);
        wide::register(&mut rules, cc);
        mem::register::<X>(&mut rules);
        ctrl::register(&mut rules, cc);
        agg::register::<X>(&mut rules);
        float::register::<X>(&mut rules);
        soft::register(&mut rules, cc);
        Self { rules, behaviors: Behaviors::upstream(), cc, fpu: FloatAbi::Double }
    }

    /// 硬件的浮点（`-march` 的 F / D）：`Soft` 没有、`Single` 只有 F、`Double`（缺省）都有。硬件没有的浮点类型走软件浮点
    /// （见 `soft.rs`）；调用约定的浮点（`*_with` 给的）不能比它宽
    pub fn fpu(mut self, fpu: FloatAbi) -> Self {
        self.fpu = fpu;
        self
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }
}

impl<X: RvXlen> Pass for LlvmToRiscv<X> {
    fn name(&self) -> &str {
        "convert-llvm-to-riscv"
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

impl<X: RvXlen> LlvmToRiscv<X> {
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
            const_pool(cx, ssa, f);
            header(cx, ssa, f);
        }
        Ok(())
    }

    /// 函数 `f` 的函数体
    fn body(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId) -> Result<(), PassError> {
        // 声明（没有函数体）
        if ssa.region(ssa.op(f).region(0)).blocks().is_empty() {
            return Ok(());
        }
        super::llvm_lower::prepare(ssa, ssa.op(f).region(0));
        let xlen = X::BITS;
        soft::retype(ssa, f, self.fpu);
        let hidden = block_args(pass, cx, ssa, f, self.cc)?;
        let sig = llvm_sig_of(ssa, f, xlen);
        // 帧对象（入口块里常量大小的 alloca）先放好，见 [`mem::frame_objects`]；结果降级时的各返回、`va_start`
        // 要知道函数的签名，不走规则
        {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            mem::frame_objects::<X>(&mut rw, f);
            if let Some(h) = hidden
                && !ctrl::demoted_returns::<X>(&mut rw, f, h)
            {
                return Err(PassError::new(pass, "返回的聚合不是 `insertvalue` 拼出来的"));
            }
            if let Some(sig) = sig.as_ref().filter(|s| s.2) {
                let mut fixed: Vec<Vec<Class>> = hidden.iter().map(|_| alloc::vec![Class::X(xlen)]).collect();
                // 聚合参数按叶子算（见 `agg.rs`）
                for (_, t, _) in sig.1.iter().flat_map(abi::leaves) {
                    fixed.push(abi::ty_parts(&t, xlen).ok_or_else(|| PassError::new(pass, "参数放不进寄存器"))?);
                }
                ctrl::va_starts(&mut rw, f, self.cc, &fixed);
            }
        }
        apply_rules(cx, ssa, f, &self.rules, &self.behaviors, |ssa, o| ssa.op(o).get::<llvm::ConstantOp>().is_some());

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

/// 函数 `f` 的块参数（寄存器宽 `xlen`）：入口块的按调用约定换成物理寄存器（见 [`entry_args`]），其余的换成虚拟
/// 寄存器类型（还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回原类型）。两倍 XLEN 宽的整数参数换成
/// 低半，高半作新参数依次添在最后（跳转传参同样排，见 `ctrl.rs` 的 `pass_args`），块开头合回原类型。
/// 结果降级成隐藏指针（见 `abi.rs`）时返回那个指针（虚拟寄存器里的拷贝）
pub(super) fn block_args<X: RvXlen>(pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId, cc: Conv<X>) -> Result<Option<ValueId>, PassError> {
    let xlen = X::BITS;
    let region = ssa.op(f).region(0);
    let blocks = ssa.region(region).blocks().to_vec();
    let Some((&entry, rest)) = blocks.split_first() else { return Ok(None) };
    let sig = llvm_sig_of(ssa, f, xlen);
    let mut b = Build::new(ssa, cx.dialects());
    if agg::flatten_entry::<X>(&mut b, entry).is_none() {
        return Err(PassError::new(pass, "聚合参数拆不开"));
    }
    let hidden = entry_args(pass, cx, &mut b, entry, cc, sig.as_ref())?;
    for &blk in rest {
        for a in b.ssa.block(blk).args().to_vec() {
            let ty = b.ty(a);
            if let Some(c) = Class::of_xlen(&ty, xlen) {
                b.retype_arg(a, c.virt());
                continue;
            }
            if wide(&ty, xlen).is_none() {
                return Err(PassError::new(pass, alloc::format!("块参数的类型 `{ty}` 放不进寄存器")));
            }
            let g: Type<'static> = Gpr::default().into();
            b.ssa.value_mut(a).set_ty(g.clone());
            let hi = b.ssa.block_mut(blk).add_arg(g, None);
            let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: alloc::vec![ty], ..Default::default() }, At::Start(blk));
            let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
            b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast);
        }
    }
    Ok(hidden)
}

/// 对函数 `f` 里的 op 逐个试 `rules`：常量（`is_const`）最后做，能折成立即数的用完就没人用了，删掉，其余的再试
pub(super) fn apply_rules(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId, rules: &RuleTable, behaviors: &Behaviors, is_const: impl Fn(&SsaCfg<'_>, OpId) -> bool) {
    let ops = Split::ops_within(ssa, f, &[]);
    let (consts, others): (Vec<OpId>, Vec<OpId>) = ops.into_iter().partition(|&o| is_const(ssa, o));
    for o in others {
        if ssa.op(o).exists() {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
            rules.apply(o, &mut rw);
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
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
        rules.apply(o, &mut rw);
    }
}

/// 函数 `f` 用到的常量池（[`F64_POOL`]）里还没有的全局量，补在 `f` 之前：`memref.global "private" constant`，
/// 初值为小端的十六进制块
pub(super) fn const_pool(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, f: OpId) {
    let Some(parent) = ssa.op(f).parent_block() else { return };
    let mut have: Vec<String> = ssa.block(parent).ops().filter_map(|o| ssa.op(o).get::<GlobalOp>().map(|g| g.sym_name)).collect();
    let mut want = Vec::new();
    for o in Split::ops_within(ssa, f, &[]) {
        let Some(a) = ssa.op(o).get::<riscv::Auipc>() else { continue };
        let Hi20::Symbol(s) = a.imm else { continue };
        if s.name.starts_with(F64_POOL) && !have.iter().any(|h| **h == *s.name) {
            have.push(String::from(&*s.name));
            want.push(String::from(&*s.name));
        }
    }
    let mut b = Build::new(ssa, cx.dialects());
    for name in want {
        let Ok(bits) = u64::from_str_radix(&name[F64_POOL.len()..], 16) else { continue };
        let hex: String = bits.to_le_bytes().iter().map(|x| alloc::format!("{x:02X}")).collect();
        b.op(
            &GlobalOp {
                sym_name: name,
                sym_visibility: Some(String::from("private")),
                type_: Cursor::fixed_type("memref<1xf64>"),
                initial_value: Some(Attribute::Builtin { name: "dense".into(), body: alloc::format!("<\"0x{hex}\">").into(), ty: None }),
                constant: true,
                alignment: Some(Attribute::Int { lit: "8".into(), ty: Some(Type::int(64)) }),
                ..Default::default()
            },
            At::Before(f),
        );
    }
}

/// 有副作用的 riscv op（结果没人用也不能删）：调用、原子、`lr` / `sc`
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("riscv.");
    matches!(n, "call" | "jal" | "jalr" | "ecall" | "ebreak") || n.starts_with("amo") || n.starts_with("lr_") || n.starts_with("sc_") || n.starts_with("csr")
}

/// 反复删掉 `root` 里结果都没人用、没有副作用的 riscv op，直到不再变化
pub(super) fn dead_code(ssa: &mut SsaCfg<'_>, root: OpId) {
    loop {
        let dead: Vec<OpId> = Split::ops_within(ssa, root, &[])
            .into_iter()
            .filter(|&o| {
                let name = ssa.op(o).name();
                name.starts_with("riscv.") && !has_effects(name) && !ssa.op(o).results().is_empty() && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses())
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

/// llvm 函数的签名（见 [`abi::llvm_sig`]）：（结果，各固定参数，是否变参）
type Sig = (Option<Ty>, Vec<Ty>, bool);

/// 函数 `f` 是 `llvm.func` 时它的签名
pub(super) fn llvm_sig_of(ssa: &SsaCfg<'_>, f: OpId, xlen: u32) -> Option<Sig> {
    let fo = ssa.op(f).get::<llvm::LLVMFuncOp>()?;
    let mlircontext::Attribute::Type(Type::Extended(t)) = &fo.function_type else { return None };
    abi::llvm_sig(t.body.as_deref()?, xlen)
}

/// 聚合类型（结构体、数组）
pub(super) const fn is_aggregate(t: &Ty) -> bool {
    matches!(t, Ty::Struct { .. } | Ty::Array(..))
}

/// 入口块参数按调用约定（[`abi::assign`]）换成物理寄存器，块开头拷到虚拟寄存器（再转回原类型给还没转换的
/// 使用者）；放在栈上的从进入时的 `sp` 起读出。两倍 XLEN 宽的整数占两个位置（低半、高半）、RV32 按整数传的
/// `f64` 也占两个：第一个位置在寄存器里时用原参数，其余在寄存器里的各添一个参数。整个在栈上的参数删掉
fn entry_args<X: RvXlen>(pass: &str, cx: PassCx<'_>, b: &mut Build<'_, '_>, entry: mlircontext::BlockId, cc: Conv<X>, sig: Option<&Sig>) -> Result<Option<ValueId>, PassError> {
    let xlen = X::BITS;
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len() + 1);
    // 结果放不进返回寄存器：调用方给的地址是隐藏的第一个参数（见 `abi.rs`）
    let demoted = sig.is_some_and(|s| s.0.as_ref().is_some_and(|t| is_aggregate(t) && !abi::ret_fits(cc, t)));
    if demoted {
        classes.push(alloc::vec![Class::X(xlen)]);
    }
    for &a in &args {
        let ty = b.ty(a);
        let Some(cs) = Class::parts(&ty, xlen) else {
            return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器")));
        };
        classes.push(cs);
    }
    let Some(mut locs) = abi::assign(cc, &classes, abi::ARG_REGS, usize::MAX, true) else {
        return Err(PassError::new(pass, "参数放不下"));
    };
    let first = b.ssa.block(entry).first_op();
    let at = move || match first {
        Some(o) => At::Before(o),
        None => At::End(entry),
    };
    let mut sp = None;
    let sp_arg = |b: &mut Build<'_, '_>, sp: &mut Option<ValueId>| {
        *sp.get_or_insert_with(|| {
            let sp_ty: Type<'static> = Gpr::x(2).into();
            b.ssa.block_mut(entry).add_arg(sp_ty, None)
        })
    };
    // 隐藏的结果地址：`a0`，拷进虚拟寄存器
    let hidden = if demoted {
        let a0 = b.ssa.block_mut(entry).add_arg(Gpr::x(10).into(), None);
        locs.remove(0);
        Some(b.value(&riscv::Addi { rs1: a0, imm: Lo12::Imm(0), ..Default::default() }, at()))
    } else {
        None
    };
    // 变参函数：没被固定参数用掉的 `a<k>`–`a7` 存到帧的最顶上（紧挨着栈上传进来的实参），先于其余帧对象
    if sig.is_some_and(|s| s.2) {
        let k = abi::va_first_reg(cc, &classes).unwrap_or(abi::ARG_REGS);
        if k < abi::ARG_REGS {
            let step = i64::from(xlen / 8);
            let s = sp_arg(b, &mut sp);
            let base = b.value(&riscv::Addi { rs1: s, imm: Lo12::Imm(-i64::from(abi::ARG_REGS - k) * step), ..Default::default() }, at());
            for j in k..abi::ARG_REGS {
                let r = b.ssa.block_mut(entry).add_arg(Gpr::x(10 + j).into(), None);
                let offset = Lo12::Imm(i64::from(j - k) * step);
                if xlen == RV32 {
                    b.op(&riscv::Sw { data: r, rs1: base, offset }, at());
                } else {
                    b.op(&riscv::Sd { data: r, rs1: base, offset }, at());
                }
            }
        }
    }
    let classes = if demoted { &classes[1..] } else { &classes[..] };
    let mut gone = Vec::new();
    // 读出来的各部分（还要拼的 RV32 `f64` 之后经 Emit 拼）
    let mut pending = Vec::new();
    for (i, ((&a, cs), ls)) in args.iter().zip(classes).zip(&locs).enumerate() {
        let old = b.ty(a);
        let pair_f64 = cs.len() == 1 && ls.len() == 2;
        let mut vals = Vec::with_capacity(ls.len());
        let mut copies = Vec::with_capacity(ls.len());
        for (p, &l) in ls.iter().enumerate() {
            let c = if pair_f64 { Class::X(xlen) } else { cs[p] };
            // 这一部分所在的参数：第一部分用原参数，其余的在寄存器里时添新参数
            let reg_arg = |b: &mut Build<'_, '_>, ty: Type<'static>| {
                if p == 0 {
                    b.ssa.value_mut(a).set_ty(ty);
                    a
                } else {
                    b.ssa.block_mut(entry).add_arg(ty, None)
                }
            };
            // 读参数寄存器的那条 op（缺省是结果的定义者）
            let mut reads = None;
            let v: ValueId = match l {
                abi::ArgLoc::X(r) => {
                    let x = reg_arg(b, Gpr::x(r).into());
                    b.value(&riscv::Addi { rs1: x, imm: Lo12::Imm(0), ..Default::default() }, at())
                }
                // 半精度：取出 NaN-boxing 的低 16 位，符号扩展
                abi::ArgLoc::F(r) if c == Class::H => {
                    let x = reg_arg(b, Fpr::f(r).into());
                    let bits = b.value(&riscv::FmvXW { rs1: x, ..Default::default() }, at());
                    reads = b.ssa.value(bits).defining_op();
                    let sh = (xlen - 16) as u8;
                    if xlen == RV32 {
                        let t = b.value(&riscv::SlliRv32 { rs1: bits, shamt: sh, ..Default::default() }, at());
                        b.value(&riscv::SraiRv32 { rs1: t, shamt: sh, ..Default::default() }, at())
                    } else {
                        let t = b.value(&riscv::Slli { rs1: bits, shamt: sh, ..Default::default() }, at());
                        b.value(&riscv::Srai { rs1: t, shamt: sh, ..Default::default() }, at())
                    }
                }
                abi::ArgLoc::F(r) => {
                    let x = reg_arg(b, Fpr::f(r).into());
                    if c == Class::F64 {
                        b.value(&riscv::FsgnjD { rs1: x, rs2: x, rd: Fpr::default() }, at())
                    } else {
                        b.value(&riscv::FsgnjS { rs1: x, rs2: x, rd: Fpr::default() }, at())
                    }
                }
                abi::ArgLoc::FInX(r) => {
                    let x = reg_arg(b, Gpr::x(r).into());
                    if c == Class::F64 {
                        b.value(&riscv::FmvDX { rs1: x, rd: Fpr::default(), ..Default::default() }, at())
                    } else {
                        b.value(&riscv::FmvWX { rs1: x, rd: Fpr::default(), ..Default::default() }, at())
                    }
                }
                abi::ArgLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = sp_arg(b, &mut sp);
                    let offset = Lo12::Imm(off);
                    let rd = Gpr::default();
                    match c {
                        Class::X(w) if w > 32 => b.value(&riscv::Ld { rs1: sp, rd, offset }, at()),
                        Class::X(w) if w > 16 => b.value(&riscv::Lw { rs1: sp, rd, offset }, at()),
                        Class::X(w) if w > 8 => b.value(&riscv::Lh { rs1: sp, rd, offset }, at()),
                        Class::H => b.value(&riscv::Lh { rs1: sp, rd, offset }, at()),
                        Class::X(1) => b.value(&riscv::Lbu { rs1: sp, rd, offset }, at()),
                        Class::X(_) => b.value(&riscv::Lb { rs1: sp, rd, offset }, at()),
                        Class::F32 => b.value(&riscv::Flw { rs1: sp, rd: Fpr::default(), offset }, at()),
                        Class::F64 => b.value(&riscv::Fld { rs1: sp, rd: Fpr::default(), offset }, at()),
                    }
                }
            };
            if !matches!(l, abi::ArgLoc::Stack(_)) {
                copies.push(reads.or_else(|| b.ssa.value(v).defining_op()).expect("刚建的拷贝"));
            }
            vals.push(v);
        }
        if pair_f64 {
            pending.push((a, old, vals, copies));
            continue;
        }
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: alloc::vec![old], ..Default::default() }, at());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    // RV32 按整数传的 f64：一对整数经栈上的临时槽拼回
    let behaviors = Behaviors::upstream();
    for (a, old, vals, copies) in pending {
        let Some(anchor) = first else { break };
        let f = {
            let mut rw = Rewriter::new(b.ssa, cx.ctx(), cx.dialects(), &behaviors);
            let mut e = Emit::<X>::new(&mut rw, anchor);
            abi::pair_to_f64(&mut e, vals[0], vals[1])
        };
        let fop = b.ssa.value(f).defining_op().expect("刚建的取数");
        let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![f], outputs: alloc::vec![old], ..Default::default() }, At::After(fop));
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(hidden)
}

#[cfg(test)]
mod test_lower;

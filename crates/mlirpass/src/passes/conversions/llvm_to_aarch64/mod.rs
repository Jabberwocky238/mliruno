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
mod carry;
mod ccmp;
mod merge;
mod mulimm;
mod smallmem;
mod switch;
mod umull;
mod vec;
mod isel;
pub(crate) use isel::Aarch64;

use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData};
use mlirformat::{ABI, AbiLoc};
use mlirformat::dialects::aarch64::{self, Aapcs64, DarwinArm64, DataReg, FpSize, Gpr, Lo12};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use self::emit::{Class, R31, XV};
use super::instruction_select::{InstructionSelect, SelectTarget};
use super::{Build, Split};
use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

/// llvm → aarch64 选指令（公共遍历见 [`InstructionSelect`]）
pub type LlvmToAarch64 = InstructionSelect<Aarch64Select<Aapcs64>>;

/// aarch64 选指令的目标差异：调用约定 `A`（AAPCS64 / Apple arm64，见 `ctrl.rs`）
pub struct Aarch64Select<A> {
    abi: core::marker::PhantomData<fn() -> A>,
}

impl Default for InstructionSelect<Aarch64Select<Aapcs64>> {
    fn default() -> Self {
        Self::new()
    }
}

impl InstructionSelect<Aarch64Select<Aapcs64>> {
    /// 按 AAPCS64（Linux 等）
    pub fn new() -> Self {
        Self::with_abi()
    }

    /// 按 Apple arm64 的调用约定（macOS 本机运行、JIT 调宿主函数），与 AAPCS64 的不同见 `ctrl.rs` 开头
    pub fn darwin() -> InstructionSelect<Aarch64Select<DarwinArm64>> {
        InstructionSelect::with_abi()
    }
}

impl<A: ABI + 'static> InstructionSelect<Aarch64Select<A>> {
    fn with_abi() -> Self {
        let mut rules = RuleTable::new();
        crate::behaviors::register_int(&mut rules, isel::Aarch64);
        mem::register(&mut rules);
        ctrl::register::<A>(&mut rules);
        crate::behaviors::register_float(&mut rules, isel::Aarch64);
        crate::behaviors::register_intr(&mut rules, isel::Aarch64);
        crate::behaviors::register_overflow(&mut rules, isel::Aarch64);
        intr::register(&mut rules);
        merge::register(&mut rules);
        carry::register(&mut rules);
        umull::register(&mut rules);
        mulimm::register(&mut rules);
        smallmem::register(&mut rules);
        ccmp::register(&mut rules);
        switch::register(&mut rules);
        crate::behaviors::register_rotate(&mut rules, isel::Aarch64);
        crate::behaviors::register_atomic(&mut rules, isel::Aarch64);
        asm::register(&mut rules);
        crate::behaviors::register_mem(&mut rules, isel::Aarch64);
        vec::register(&mut rules);
        Self::with_rules(Aarch64Select { abi: core::marker::PhantomData }, rules)
    }
}

impl<A: ABI + 'static> SelectTarget for Aarch64Select<A> {
    fn vector_bits() -> u32 {
        <isel::Aarch64 as crate::behaviors::ISelTarget>::VECTOR_BITS
    }

    fn vector_op(op: crate::VecOp, lane: u32, float: bool) -> bool {
        <isel::Aarch64 as crate::behaviors::ISelTarget>::vector_op(op, lane, float)
    }

    fn name(&self) -> &str {
        "convert-llvm-to-aarch64"
    }

    fn prologue(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, behaviors: &Behaviors) -> Result<bool, PassError> {
        let region = ssa.op(f).region(0);
        super::overflow_idiom::recognize(ssa, cx.dialects(), region, false);
        super::llvm_lower::prepare(ssa, region);
        let blocks = ssa.region(region).blocks().to_vec();
        let Some((&entry, rest)) = blocks.split_first() else { return Ok(false) };
        let mut b = Build::new(ssa, cx.dialects());
        let attrs = b.ssa.op(f).get::<llvm::LLVMFuncOp>().and_then(|x| x.arg_attrs);
        entry_args::<A>(pass, &mut b, entry, attrs.as_ref())?;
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
                let g: Ty = XV.into();
                let h_ty = b.ssa.cfg().interners().legacy_ty(&g);
                b.ssa.value_mut(a).set_ty(h_ty);
                let h_ty = b.ssa.cfg().interners().legacy_ty(&g);
                let hi = b.ssa.block_mut(blk).add_arg(h_ty, None);
                let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&ty)];
                let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: h_outputs, ..Default::default() }, At::Start(blk));
                let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
                b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast);
            }
        }
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
        mem::frame_objects(&mut rw, f);
        Ok(true)
    }

    /// 常量最后；`llvm.resume` 也最后（要落地块已转换，取它的异常指针）；Rust `as` 夹紧链的内层（比较与内两层 select）
    /// 放第 1 轮：外层 select 先把整条链认成一条饱和的 `fcvtz*`，它们就没人用了
    fn round(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> u8 {
        if ssa.op(o).is::<llvm::ConstantOp>() || ssa.op(o).is::<llvm::ResumeOp>() {
            2
        } else if crate::behaviors::saturating_inner(ssa, o) || chain_splat(ssa, o) || intr::sign_mask_for_float(ssa, o) || crate::behaviors::three_way_part(ssa, o) {
            1
        } else {
            0
        }
    }

    /// 加宽乘里只作中间值的 64 位洗牌规则做完后也没人用了
    fn dead_llvm(&self, name: &str) -> bool {
        matches!(name, "llvm.insertvalue" | "llvm.mlir.undef" | "llvm.mlir.poison" | "llvm.shufflevector")
    }

    fn join(&self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
        join_vectors(ssa, root);
    }

    fn removable(&self, name: &str) -> bool {
        name.starts_with("aarch64.") && !has_effects(name)
    }
}

/// 有副作用的 aarch64 op（结果没人用也不能删）：调用、系统指令
/// 夹紧链界限的常量铺满（[`splat_scalar`](crate::behaviors::splat_scalar) 是常量，只给 fcmp / select 用），以及只给这样的
/// 铺满用的 insertelement：放第 1 轮，等外层 select 认完链（先转成 `dup` 就认不出常量了），认成了就没人用、直接删
fn chain_splat(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    use crate::consts::ConstQuery;
    let op = ssa.op(o);
    let Some(&r) = op.results().first() else { return false };
    let chain_users = |v: mlircontext::ValueId| {
        let u = ssa.value(v).uses();
        !u.is_empty() && u.iter().all(|u| ssa.op(u.op).is::<llvm::FCmpOp>() || ssa.op(u.op).is::<llvm::SelectOp>())
    };
    let const_splat = |v: mlircontext::ValueId| crate::behaviors::splat_scalar(ssa, v).is_some_and(|s| ssa.const_attr(s).is_some()) && chain_users(v);
    if op.is::<llvm::ShuffleVectorOp>() {
        return const_splat(r);
    }
    if op.is::<llvm::InsertElementOp>() {
        let u = ssa.value(r).uses();
        return !u.is_empty() && u.iter().all(|u| ssa.op(u.op).is::<llvm::ShuffleVectorOp>() && const_splat(ssa.op(u.op).result(0)));
    }
    false
}

fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("aarch64.");
    // asm_blob：内联汇编整段编码，没有输出（isb / dmb / dsb、自旋提示）时结果只剩 clobber，也不能删
    matches!(n, "bl" | "blr" | "invoke" | "landing_pad" | "svc" | "hvc" | "smc" | "sys" | "sysl" | "msr" | "brk" | "hlt" | "udf" | "asm_blob" | "ldar" | "ldarw" | "ldarh" | "ldarb")
}

/// 向量的成对转换 `!aarch64.v<排列>` → llvm 值 → `!aarch64.q` / `s` / `d`（结果的排列与使用者要的虚拟寄存器类型不同名；
/// 标量浮点是第 0 道）：
/// 都是同一个 128 位寄存器，直接接上；虚拟的 `w` → `x` 同样直接接上；余下的交给 [`ReconcileUnrealizedCasts`]
fn join_vectors(ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
    let q = |t: Ty| aarch64::Fpr::try_from(t).is_ok_and(|f| f.size == FpSize::Q);
    for o in Split::ops_within(ssa, root, &[]) {
        let Some(c) = ssa.op(o).get::<UnrealizedConversionCast>() else { continue };
        let ([x], [out]) = (&c.inputs[..], ssa.op(o).results()) else { continue };
        let (x, out) = (*x, *out);
        let Some(first) = ssa.value(x).defining::<UnrealizedConversionCast>() else { continue };
        let [src] = first.inputs[..] else { continue };
        // 向量 ⇄ 标量浮点也是同一个寄存器：取出的第 0 道按读它的 op 的宽度读；写 `s` / `d` 的指令把高位清零，就是只有第 0 道的向量
        let fp = |t: Ty| aarch64::Fpr::try_from(t).is_ok();
        let (a, b) = (ssa.value(src).ty(), ssa.value(out).ty());
        // 虚拟的 w → x（零扩展的取数 `ldrb` / `ldrh` / `ldr w` 的结果在定义转换前就被当 x 取用了）：写 w 清零高 32 位，同一个寄存器
        let virt_gpr = |t: Ty, wide: bool| Gpr::try_from(t).is_ok_and(|g| g.wide == wide && g.num.is_none());
        if (fp(a) && fp(b) && (q(a) || q(b))) || (virt_gpr(a, false) && virt_gpr(b, true)) {
            ssa.value_mut(out).replace_all_uses(src);
        }
    }
}

/// 入口块参数按调用约定（[`ctrl::Conv::assign`]）换成物理寄存器，块开头拷到虚拟寄存器（再转回 llvm 类型给还没转换的
/// 使用者）；`i128` 的高半添一个参数；放在栈上的从进入时的 `sp` 起读出，参数删掉。`attrs`：函数的 `arg_attrs`
fn entry_args<A: ABI + 'static>(pass: &str, b: &mut Build<'_, '_>, entry: mlircontext::BlockId, attrs: Option<Attr>) -> Result<(), PassError> {
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len());
    for &a in &args {
        let ty = b.ty(a);
        match Class::parts(&ty) {
            Some(cs) => classes.push(cs),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器"))),
        }
    }
    let locs = ctrl::Conv::<A>::of_attrs(attrs, args.len()).assign(&classes);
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
                AbiLoc::Gpr(n) | AbiLoc::Fpr(n) => {
                    let phys = ctrl::reg(c, n);
                    // 第一部分用原参数，其余的添新参数
                    let x = if p == 0 {
                        let h_ty = b.ssa.cfg().interners().legacy_ty(&Type::from(phys));
                        b.ssa.value_mut(a).set_ty(h_ty);
                        a
                    } else {
                        let h_ty = b.ssa.cfg().interners().legacy_ty(&Type::from(phys));
                        b.ssa.block_mut(entry).add_arg(h_ty, None)
                    };
                    // AAPCS64 不保证窄整数的高位：按约定扩展（`i1` 取最低位），同时也就拷进了虚拟寄存器
                    let v = match (phys, c) {
                        (DataReg::Gpr(_), Class::X(1)) => b.value(&aarch64::AndImm { rn: x, rd: XV, imm: 1, ..Default::default() }, at()),
                        (DataReg::Gpr(_), _) => b.value(&aarch64::AddImm { rn: x, rd: XV, imm: Lo12::Imm(0), lsl12: false, ..Default::default() }, at()),
                        (DataReg::Fpr(f), _) if f.size == FpSize::Q => b.value(&aarch64::OrrV { rn: x, rm: x, rd: aarch64::VBytes::Q, ..Default::default() }, at()),
                        (DataReg::Fpr(f), _) => b.value(&aarch64::Fmov { rn: x, rd: emit::fv(f.size), ..Default::default() }, at()),
                    };
                    copies.push(b.ssa.value(v).defining_op().expect("刚建的拷贝"));
                    v
                }
                AbiLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = *sp.get_or_insert_with(|| {
                        let sp_ty: Ty = Gpr::x(R31).into();
                        let h_ty = b.ssa.cfg().interners().legacy_ty(&sp_ty);
                        b.ssa.block_mut(entry).add_arg(h_ty, None)
                    });
                    let offset = Lo12::Imm(off);
                    let rt = DataReg::Gpr(XV);
                    let unscaled = false;
                    let w32 = DataReg::Gpr(Gpr { wide: false, num: None });
                    match c {
                        // `i1` 取最低位（同寄存器里的）：调用方不保证其余各位
                        Class::X(1) => {
                            let x = b.value(&aarch64::Ldrb { rt: w32, rn: sp, offset, unscaled, ..Default::default() }, at());
                            b.value(&aarch64::AndImm { rn: x, rd: XV, imm: 1, ..Default::default() }, at())
                        }
                        // 高位不定义的约定：零扩展取数（同 LLVM）
                        Class::X(w) if w <= 8 => b.value(&aarch64::Ldrb { rt: w32, rn: sp, offset, unscaled, ..Default::default() }, at()),
                        Class::X(w) if w <= 16 => b.value(&aarch64::Ldrh { rt: w32, rn: sp, offset, unscaled, ..Default::default() }, at()),
                        Class::X(w) if w <= 32 => b.value(&aarch64::Ldr { rt: w32, rn: sp, offset, unscaled, ..Default::default() }, at()),
                        Class::X(_) => b.value(&aarch64::Ldr { rt, rn: sp, offset, unscaled, ..Default::default() }, at()),
                        Class::F32 | Class::F64 | Class::V { .. } => {
                            let size = c.fp_reg().expect("浮点");
                            b.value(&aarch64::Ldr { rt: DataReg::Fpr(aarch64::Fpr { size, num: None }), rn: sp, offset, unscaled, ..Default::default() }, at())
                        }
                    }
                }
            };
            vals.push(v);
        }
        let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&old)];
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: h_outputs, ..Default::default() }, at());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(())
}


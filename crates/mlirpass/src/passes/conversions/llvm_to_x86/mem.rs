//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` / `i8` / `i16` → `movzx r32, byte / word ptr`，`i32` → `mov r32`（零扩展；只给 `sext` 用时
//!   `movsx` / `movsxd`；`i1` 存的是 0 / 1），`i64` / `ptr` → `mov r64`；`f32` / `f64` → `movss` / `movsd`。存数 `mov byte / word / dword / qword ptr`、
//!   `movss` / `movsd`。原子的（带 `ordering`）按 x86 的 C++ 映射：取数、release 存数都是普通的 `mov`，seq_cst 存数之后一条 `mfence`。
//! - 地址是"基址 + 常量"（`lea` 立即数）时折进访存指令的位移。
//! - `getelementptr` 按 [`LlvmTy`] 的布局算：常量部分合成一个位移，动态下标按元素大小 `lea` 缩放（1 / 2 / 4 / 8）或乘。

use alloc::vec::Vec;

use mlircontext::{AttrData, OpId, ValueId, Ty, Context};
use mlirformat::dialects::llvm::{self, AtomicOrdering};
use mlirformat::dialects::x86::{self, Addr, Disp, Gpr, Size};

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use crate::behaviors::LlvmTy;
use super::emit::{Class, Emit, VV, XV, at, is_mask};
use crate::RuleRewriter;

/// 32 位虚拟通用寄存器（`pextrw` 的结果）
const XD: x86::Gpr = x86::Gpr { size: Size::D, num: None };

/// 地址拆成（基址, 位移）：基址是 `lea` 基址 + 常量时折进去
pub(super) fn address(e: &Emit<'_, '_, '_>, v: ValueId) -> (ValueId, Addr) {
    if let Some(l) = e.rw.ssa().value(v).defining::<x86::LeaRm>()
        && let (Some(b), None, Disp::Imm(k)) = (l.base, l.index, &l.addr.disp)
        && !l.addr.rip
        && l.width == x86::OpWidth::W64
        && l.dst.num.is_none()
    {
        return (b, at(*k));
    }
    (v, at(0))
}

/// 登记本文件的规则
/// 读写的种类：1 / 8 / 16 / 32 / 64 位整数、单 / 双精度、xmm 里的向量（掩码不做）
pub(super) fn mem_kind(ctx: &Context, t: Ty) -> Option<Class> {
    if is_mask(ctx, t) {
        return None;
    }
    let c = Class::of(ctx, t)?;
    matches!(c, Class::X(1 | 8 | 16 | 32 | 64) | Class::F32 | Class::F64 | Class::V { .. }).then_some(c)
}

/// `op`（llvm.load）的结果只给 `llvm.sext` 用：取数直接符号扩展（`movsx` / `movsxd`）
pub(super) fn only_sext(rw: &RuleRewriter<'_, '_>, op: OpId) -> bool {
    let ssa = rw.ssa();
    let uses = ssa.value(ssa.op(op).results()[0]).uses();
    !uses.is_empty() && uses.iter().all(|u| ssa.op(u.op).is::<llvm::SExtOp>())
}

/// 读：窄整数零扩展取（`movzx` / `mov r32`，高 32 位清零）；`sext`：符号扩展取（只给 `llvm.sext` 用时）
pub(super) fn mem_load(e: &mut Emit<'_, '_, '_>, c: Class, (b, addr): (ValueId, Addr), sext: bool) -> ValueId {
    let base = Some(b);
    let d = Gpr { size: Size::D, num: None };
    match c {
        Class::X(1 | 8) if sext => e.v(&x86::MovsxRm { base, index: None, addr, msize: 1, width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
        Class::X(16) if sext => e.v(&x86::MovsxRm { base, index: None, addr, msize: 2, width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
        Class::X(32) if sext => e.v(&x86::MovsxdRm { base, index: None, addr, dst: XV, ..Default::default() }),
        Class::X(1 | 8) => e.v(&x86::MovzxRm { base, index: None, addr, msize: 1, width: x86::OpWidth::W32, dst: d, ..Default::default() }),
        Class::X(16) => e.v(&x86::MovzxRm { base, index: None, addr, msize: 2, width: x86::OpWidth::W32, dst: d, ..Default::default() }),
        Class::X(32) => e.v(&x86::MovRm { base, addr, rd: d, ..Default::default() }),
        Class::X(_) => e.v(&x86::MovRm { base, addr, rd: XV, ..Default::default() }),
        Class::F32 => e.v(&x86::MovssRm { base, index: None, addr, dst: VV, ..Default::default() }),
        Class::F64 => e.v(&x86::MovsdRm { base, index: None, addr, dst: VV, ..Default::default() }),
        Class::V { bits: 128, .. } => e.v(&x86::MovdquRm { base, index: None, addr, dst: VV, ..Default::default() }),
        // 短向量：movsd / movss 读进低位、其余清零；16 位的经通用寄存器 movd
        Class::V { bits: 64, .. } => e.v(&x86::MovsdRm { base, index: None, addr, dst: VV, ..Default::default() }),
        Class::V { bits: 32, .. } => e.v(&x86::MovssRm { base, index: None, addr, dst: VV, ..Default::default() }),
        Class::V { .. } => {
            let w = e.v(&x86::MovsxRm { base, index: None, addr, msize: 2, width: x86::OpWidth::W64, dst: XV, ..Default::default() });
            e.v(&x86::MovdRg { src1: w, dst: VV, ..Default::default() })
        }
    }
}

/// 写
pub(super) fn mem_store(e: &mut Emit<'_, '_, '_>, c: Class, (b, addr): (ValueId, Addr), data: ValueId) {
    let base = Some(b);
    let size = match c {
        Class::X(1 | 8) => Size::B,
        Class::X(16) => Size::W,
        Class::X(32) => Size::D,
        _ => Size::Q,
    };
    match c {
        Class::F32 => e.op(&x86::MovssMr { src1: data, base, index: None, addr, ..Default::default() }),
        Class::F64 => e.op(&x86::MovsdMr { src1: data, base, index: None, addr, ..Default::default() }),
        Class::V { bits: 128, .. } => e.op(&x86::MovdquMr { src1: data, base, index: None, addr, ..Default::default() }),
        Class::V { bits: 64, .. } => e.op(&x86::MovsdMr { src1: data, base, index: None, addr, ..Default::default() }),
        Class::V { bits: 32, .. } => e.op(&x86::MovssMr { src1: data, base, index: None, addr, ..Default::default() }),
        Class::V { .. } => {
            let w = e.v(&x86::PextrwGri { src1: data, imm: 0, dst: XD, ..Default::default() });
            e.op(&x86::MovMr { base, addr, src: w, size: Size::W, ..Default::default() })
        }
        Class::X(_) => e.op(&x86::MovMr { base, addr, src: data, size, ..Default::default() }),
    };
}

/// 原子序的屏障：x86 的读写本来就有序，只有 seq_cst 写之后要 `mfence`
pub(super) fn mem_fence(e: &mut Emit<'_, '_, '_>, o: Option<AtomicOrdering>, load: bool, after: bool) {
    if !load && after && o == Some(AtomicOrdering::SeqCst) {
        e.op(&x86::Mfence::default());
    }
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 rsp"之下（`rsp_in - 偏移`，按对齐向下排；
/// 进入时 `rsp_in ≡ 8 (mod 16)`，所以对齐 16 以上的偏移取 `≡ 8`），结果是 `lea rd, [rsp_in - 偏移]`。
/// 寄存器分配建栈帧时把这片区域算进帧里，并把 rsp_in 换成帧指针。动态大小、不在入口块里的 alloca 不转。
pub(super) fn frame_objects(rw: &mut RuleRewriter<'_, '_>, f: OpId) {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).regions()[0]).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let AttrData::Type(elem) = ctx.attr_data(a.elem_type) else { continue };
        let Some((size, natural)) = LlvmTy::slot::<crate::P64>(ctx, *elem) else { continue };
        let mut e = Emit::new(rw, op);
        let Some(count) = e.const_int(ctx, a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match a.alignment.map(|x| ctx.attr_data(x)) {
            Some(a @ AttrData::Int { .. }) => a.as_i64().and_then(|v| u64::try_from(v).ok()).unwrap_or(1).max(natural),
            _ => natural,
        }
        .max(1);
        off += size * count.max(1);
        off = if align > 8 { (off.saturating_sub(8)).div_ceil(align) * align + 8 } else { off.div_ceil(align) * align };
        let sp = e.sp(ctx);
        let v = e.add_imm(sp, -(off as i64));
        Cast::replace(e.rw, op, &[v]);
    }
}

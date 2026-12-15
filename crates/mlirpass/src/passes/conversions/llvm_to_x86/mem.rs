//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` / `i8` / `i16` → `movsx r64, byte / word ptr`，`i32` → `movsxd`（符号扩展到 64 位，正合值的约定；
//!   `i1` 存的是 0 / 1），`i64` / `ptr` → `mov r64`；`f32` / `f64` → `movss` / `movsd`。存数 `mov byte / word / dword / qword ptr`、
//!   `movss` / `movsd`。原子的（带 `ordering`）按 x86 的 C++ 映射：取数、release 存数都是普通的 `mov`，seq_cst 存数之后一条 `mfence`。
//! - 地址是"基址 + 常量"（`lea` 立即数）时折进访存指令的位移。
//! - `getelementptr` 按 [`Ty`] 的布局算：常量部分合成一个位移，动态下标按元素大小 `lea` 缩放（1 / 2 / 4 / 8）或乘。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm::{self, AtomicOrdering};
use mlirformat::dialects::x86::{self, Addr, Disp, Size};

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, parse_int};
use super::emit::{Class, Emit, VV, XV, at, is_mask};
use crate::{Rewriter, Rule, RuleTable};

/// 32 位虚拟通用寄存器（`pextrw` 的结果）
const XD: x86::Gpr = x86::Gpr { size: Size::D, num: None };

/// 地址拆成（基址, 位移）：基址是 `lea` 基址 + 常量时折进去
fn address(e: &Emit<'_, '_, '_>, v: ValueId) -> (ValueId, Addr) {
    if let Some(l) = e.rw.ssa().value(v).defining::<x86::Lea>()
        && let (Some(b), None, Disp::Imm(k)) = (l.base, l.index, &l.addr.disp)
        && !l.addr.rip
        && l.rd.num.is_none()
    {
        return (b, at(*k));
    }
    (v, at(0))
}

/// llvm.load
struct Load;

impl<'a> Rule<'a> for Load {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(&r.res) else { return false };
        if !matches!(c, Class::X(1 | 8 | 16 | 32 | 64) | Class::F32 | Class::F64 | Class::V { .. }) || is_mask(&r.res) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(p) = e.get(r.addr) else { return false };
        let (b, addr) = address(&e, p);
        let base = Some(b);
        let v = match c {
            Class::X(1 | 8) => e.v(&x86::MovsxRm { base, index: None, addr, msize: 1, width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
            Class::X(16) => e.v(&x86::MovsxRm { base, index: None, addr, msize: 2, width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
            Class::X(32) => e.v(&x86::MovsxdRm { base, index: None, addr, dst: XV, ..Default::default() }),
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
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.store
struct Store;

impl<'a> Rule<'a> for Store {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(rw.ssa().value(r.value).ty()) else { return false };
        if is_mask(rw.ssa().value(r.value).ty()) {
            return false;
        }
        let size = match c {
            Class::X(1 | 8) => Size::B,
            Class::X(16) => Size::W,
            Class::X(32) => Size::D,
            Class::X(64) => Size::Q,
            Class::X(_) => return false,
            Class::F32 | Class::F64 | Class::V { .. } => Size::Q,
        };
        let mut e = Emit::new(rw, op);
        let (Some(data), Some(p)) = (e.get(r.value), e.get(r.addr)) else { return false };
        let (b, addr) = address(&e, p);
        let base = Some(b);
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
        if r.ordering == Some(AtomicOrdering::SeqCst) {
            e.op(&x86::Mfence::default());
        }
        e.rw.erase(op);
        true
    }
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr
struct Gep;

impl<'a> Rule<'a> for Gep {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::Type(t) = &r.elem_type else { return false };
        let Some(elem) = Ty::of(t) else { return false };
        let Attribute::DenseArray { values, .. } = &r.raw_constant_indices else { return false };
        let Some(raw) = values.iter().map(|v| parse_int(v)).collect::<Option<Vec<i64>>>() else { return false };

        let mut e = Emit::new(rw, op);
        // 常量偏移，以及（动态下标，元素大小）
        let mut off: i64 = 0;
        let mut terms: Vec<(ValueId, i64)> = Vec::new();
        let mut dynamic = r.dynamic_indices.iter();
        let mut cur = &elem;
        for (i, &k) in raw.iter().enumerate() {
            let idx = if k == DYNAMIC {
                let Some(&v) = dynamic.next() else { return false };
                e.const_int(v).map_or(Err(v), Ok)
            } else {
                Ok(k)
            };
            let (scale, next) = if i == 0 {
                (cur.size() as i64, cur)
            } else if let Ty::Struct { .. } = cur {
                let Ok(k) = idx else { return false };
                let Some(fo) = cur.field_offset(k as usize) else { return false };
                off += fo as i64;
                cur = cur.element(Some(k as usize)).expect("field_offset 已检查");
                continue;
            } else {
                let Some(next) = cur.element(None) else { return false };
                (next.size() as i64, next)
            };
            match idx {
                Ok(k) => off = off.wrapping_add(k.wrapping_mul(scale)),
                Err(v) => terms.push((v, scale)),
            }
            cur = next;
        }

        let Some(mut acc) = e.get(r.base) else { return false };
        for (v, scale) in terms {
            let Some(x) = e.get(v) else { return false };
            acc = match scale {
                0 => continue,
                1 | 2 | 4 | 8 => e.add_scaled(acc, x, scale as u8),
                s => {
                    let k = e.li(s);
                    let z = e.mul(x, k);
                    e.add(acc, z)
                }
            };
        }
        acc = e.add_imm(acc, off);
        Cast::replace(e.rw, op, &[acc]);
        true
    }
}

/// llvm.mlir.addressof：`lea rd, [rip + sym]`
struct AddressOf;

impl<'a> Rule<'a> for AddressOf {
    type Root = llvm::AddressOfOp;

    fn rewrite(&self, r: &llvm::AddressOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::SymbolRef(path) = &r.global_name else { return false };
        let Some(name) = path.last() else { return false };
        let name = alloc::string::String::from(&**name);
        let mut e = Emit::new(rw, op);
        let v = e.addr_of(&name);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(Load).add(Store).add(Gep).add(AddressOf);
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 rsp"之下（`rsp_in - 偏移`，按对齐向下排；
/// 进入时 `rsp_in ≡ 8 (mod 16)`，所以对齐 16 以上的偏移取 `≡ 8`），结果是 `lea rd, [rsp_in - 偏移]`。
/// 寄存器分配建栈帧时把这片区域算进帧里，并把 rsp_in 换成帧指针。动态大小、不在入口块里的 alloca 不转。
pub(super) fn frame_objects(rw: &mut Rewriter<'_, '_>, f: OpId) {
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).region(0)).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let Attribute::Type(elem) = &a.elem_type else { continue };
        let Some(t) = Ty::of(elem) else { continue };
        let mut e = Emit::new(rw, op);
        let Some(count) = e.const_int(a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match &a.alignment {
            Some(Attribute::Int { lit, .. }) => lit.parse::<u64>().unwrap_or(1).max(t.align()),
            _ => t.align(),
        }
        .max(1);
        off += t.size() * count.max(1);
        off = if align > 8 { (off.saturating_sub(8)).div_ceil(align) * align + 8 } else { off.div_ceil(align) * align };
        let sp = e.sp();
        let v = e.add_imm(sp, -(off as i64));
        Cast::replace(e.rw, op, &[v]);
    }
}

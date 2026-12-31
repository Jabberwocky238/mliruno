//! 原子读改写的选指令规则：`cmpxchg`、`atomicrmw`、`fence`。不是 pass。原子取数 / 存数见 `mem.rs`（x86 的取数、存数本来就是原子的）。
//!
//! - `cmpxchg`：期望值放进 `rax`（按值的位宽），`lock cmpxchg [p], 新值`；旧值在 `rax`，ZF 表示相等。结果 {旧值, 相等}
//!   只给 `extractvalue` 用：旧值拷回虚拟寄存器（高位不定义），相等是紧跟着的 `sete`。
//! - `atomicrmw`：`xchg` → `xchg [p], r`（带内存操作数时自带锁），`add` → `lock xadd`，`sub` → `lock xadd` 加相反数；
//!   其余（`and` / `or` / `xor` / `nand`、最值、浮点）要 `cmpxchg` 循环，还没做（规则不匹配）。
//! - x86 是 TSO：各种序都用同一条带锁的指令（本身就是全屏障）。
//! - `fence`：`mfence`；单线程作用域（`atomic_signal_fence`）不出指令。


use mlircontext::{OpId, RegionId, Ty, TypeData, ValueId, AttrData};
use mlircontext::At;
use mlirformat::dialects::llvm::{self, AtomicBinOp};
use mlirformat::dialects::x86::{self, EncVariant, Gpr, Size};

use crate::behaviors::{cmpxchg_users, deliver_cmpxchg, ISel as _};
use crate::passes::conversions::Cast;
use super::emit::{CC_E, Class, Emit, XV, at};
use crate::{PassRewriter, RuleRewriter};

/// 整数 / 指针值的访存大小
fn int_size(rw: &RuleRewriter<'_, '_>, v: ValueId) -> Option<Size> {
    let ctx = rw.ctx();
    Some(match Class::of(ctx, rw.ssa().value(v).ty())?.width()? {
        8 => Size::B,
        16 => Size::W,
        32 => Size::D,
        64 => Size::Q,
        _ => return None,
    })
}

/// 按位宽 `s` 的虚拟寄存器
const fn sized(s: Size) -> Gpr {
    Gpr { size: s, num: None }
}

/// 按位宽 `s` 的 `rax`
const fn rax(s: Size) -> Gpr {
    Gpr { size: s, num: Some(0) }
}

/// llvm.cmpxchg（[`ISel::cmpxchg`](crate::behaviors::ISel::cmpxchg) 的目标原语）
pub(super) fn cmpxchg(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::AtomicCmpXchgOp) -> bool {
    let ctx = rw.ctx();
    let Some(s) = int_size(rw, r.cmp) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(users) = cmpxchg_users(&e, op) else { return false };
    let (Some(want), Some(new), Some(p)) = (e.get(r.cmp), e.get(r.val), e.get(r.ptr)) else { return false };
    // 整个 rax 拷（8 / 16 位的 mov 要读入旧值；cmpxchg 只看低位）
    let a = e.mv_to(want, rax(Size::Q));
    // `lock` 前缀的那一行：每个宽度两行（不带、带 `lock`），依次 8 / 16 / 32 / 64 位
    let (width, lock) = match s {
        Size::B => (x86::OpWidth::W8, EncVariant(2)),
        Size::W => (x86::OpWidth::W16, EncVariant(4)),
        Size::D => (x86::OpWidth::W32, EncVariant(6)),
        Size::Q => (x86::OpWidth::W64, EncVariant(8)),
    };
    let (base, index, addr) = (Some(p), None, at(0));
    let x = e.op(&x86::CmpxchgMr { src2: new, rax: a, base, index, addr, enc: lock, width, rax_out: rax(s), ..Default::default() });
    let (old, zf) = (e.rw.ssa().op(x).results()[0], e.rw.ssa().op(x).results()[1]);
    // `sete` 紧跟着 `cmpxchg`（中间只有不改标志的 `mov`）
    let eq = e.setcc(zf, CC_E);
    let old = e.mv_to(old, XV);
    deliver_cmpxchg(ctx, &mut e, users, old, eq);
    e.rw.erase(op);
    true
}

/// llvm.atomicrmw（[`ISel::atomic_rmw`](crate::behaviors::ISel::atomic_rmw) 的目标原语）
pub(super) fn atomic_rmw(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::AtomicRMWOp) -> bool {
    let Some(s) = int_size(rw, r.val) else { return false };
    if !matches!(r.bin_op, AtomicBinOp::Xchg | AtomicBinOp::Add | AtomicBinOp::Sub) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(p)) = (e.get(r.val), e.get(r.ptr)) else { return false };
    let (base, index, addr) = (Some(p), None, at(0));
    let old = match r.bin_op {
        AtomicBinOp::Xchg => e.v(&x86::XchgMr { src1: x, base, index, addr, dst: sized(s), ..Default::default() }),
        _ => {
            let x = if r.bin_op == AtomicBinOp::Sub { e.neg(x) } else { x };
            // `lock xadd` 那一行：各位宽依次 m16、m32、m64、m8，各自不带锁、带锁两行
            let row: u8 = match s {
                Size::W => 1,
                Size::D => 3,
                Size::Q => 5,
                Size::B => 7,
            };
            e.v(&x86::XaddMr { src1: x, base, index, addr, enc: EncVariant(row + 1), dst: sized(s), ..Default::default() })
        }
    };
    let old = e.mv_to(old, XV);
    Cast::replace(e.rw, op, &[old]);
    true
}


/// 选指令之前：x86 没有单条指令、又要返回旧值的 atomicrmw（and / or / xor / nand / max / min / umax / umin）展开成 cmpxchg
/// 循环（同 LLVM 的 AtomicExpand）：前半块读旧值跳进循环；循环里算新值、`cmpxchg`，失败带着读到的值回到循环头；结果是成功那轮的旧值
pub(super) fn expand_rmw(rw: &mut PassRewriter<'_, '_>, region: RegionId) {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let todo: alloc::vec::Vec<OpId> = ssa
        .region(region)
        .blocks()
        .iter()
        .flat_map(|&blk| ssa.block(blk).ops())
        // 只挑出种类；xchg / add / sub 在下面取出结构体后跳过
        .filter(|&o| ssa.op(o).is::<llvm::AtomicRMWOp>())
        .collect();
    for o in todo {
        let Some(r) = rw.ssa().op(o).get::<llvm::AtomicRMWOp>() else { continue };
        let res = rw.ssa().op(o).results()[0];
        let ty = rw.ty_of(res);
        if !matches!(ctx.ty_data(ty), TypeData::Integer { width: 8 | 16 | 32 | 64, .. }) {
            continue;
        }
        let pred = match r.bin_op {
            AtomicBinOp::Max => Some(llvm::ICmpPredicate::Sgt),
            AtomicBinOp::Min => Some(llvm::ICmpPredicate::Slt),
            AtomicBinOp::Umax => Some(llvm::ICmpPredicate::Ugt),
            AtomicBinOp::Umin => Some(llvm::ICmpPredicate::Ult),
            AtomicBinOp::And | AtomicBinOp::Or | AtomicBinOp::Xor | AtomicBinOp::Nand => None,
            _ => continue,
        };
        let Some(init_block) = rw.ssa().op(o).parent_block() else { continue };
        let Some(next) = rw.ssa().op(o).next() else { continue };
        let loop_block = rw.split_block(o);
        let old = rw.add_arg(loop_block, ty);
        let end_block = rw.split_block(next);
        let t = ty;
        // 前半块：读旧值，跳进循环
        let init = rw.new_value(&llvm::LoadOp { addr: r.ptr, res: t, ..Default::default() }, At::End(init_block));
        rw.create_at(&llvm::BrOp { dest: loop_block, dest_operands: alloc::vec![init], ..Default::default() }, At::End(init_block));
        // 循环：新值、cmpxchg
        let at = At::Before(o);
        let new = match (r.bin_op, pred) {
            (_, Some(p)) => {
                let c = rw.new_value(&llvm::ICmpOp { lhs: old, rhs: r.val, predicate: p, res: mlircontext::Ty::I1, ..Default::default() }, at);
                rw.new_value(&llvm::SelectOp { condition: c, true_value: old, false_value: r.val, res: t, ..Default::default() }, at)
            }
            (AtomicBinOp::And, _) => rw.new_value(&llvm::AndOp { lhs: old, rhs: r.val, res: t, ..Default::default() }, at),
            (AtomicBinOp::Or, _) => rw.new_value(&llvm::OrOp { lhs: old, rhs: r.val, res: t, ..Default::default() }, at),
            (AtomicBinOp::Xor, _) => rw.new_value(&llvm::XOrOp { lhs: old, rhs: r.val, res: t, ..Default::default() }, at),
            _ => {
                let a = rw.new_value(&llvm::AndOp { lhs: old, rhs: r.val, res: t, ..Default::default() }, at);
                let m1 = rw.new_value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(-1, Some(ty))), res: t, ..Default::default() }, at);
                rw.new_value(&llvm::XOrOp { lhs: a, rhs: m1, res: t, ..Default::default() }, at)
            }
        };
        // 失败时的次序不能带 release
        let failure = match r.ordering {
            llvm::AtomicOrdering::Release => llvm::AtomicOrdering::Monotonic,
            llvm::AtomicOrdering::AcqRel => llvm::AtomicOrdering::Acquire,
            o => o,
        };
        let pair = crate::passes::conversions::arith_to_llvm::llvm_struct(ctx, &[ty, Ty::I1]);
        let pair = pair;
        let cx = rw.new_value(&llvm::AtomicCmpXchgOp { ptr: r.ptr, cmp: old, val: new, success_ordering: r.ordering, failure_ordering: failure, res: pair, ..Default::default() }, at);
        let seen = rw.new_value(&llvm::ExtractValueOp { container: cx, position: crate::passes::conversions::positions(ctx, &[0]), res: t, ..Default::default() }, at);
        let ok = rw.new_value(&llvm::ExtractValueOp { container: cx, position: crate::passes::conversions::positions(ctx, &[1]), res: mlircontext::Ty::I1, ..Default::default() }, at);
        rw.create_at(&llvm::CondBrOp { condition: ok, true_dest: end_block, false_dest: loop_block, false_dest_operands: alloc::vec![seen], ..Default::default() }, at);
        rw.replace_all_uses(res, old);
        rw.erase(o);
    }
}

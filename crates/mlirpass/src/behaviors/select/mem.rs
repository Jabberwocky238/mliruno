//! 访存的公共选法（SPEC 清单 A，第 5 步）：`llvm.getelementptr` 的下标折叠，`llvm.load` / `llvm.store`（目标给种类、
//! 寻址方式、读写指令与原子序的屏障，见 [`ISel::mem_kind`] 一组）。各目标只答两件事：类型布局（指针宽，
//! [`ISel::layout_ty`]）与一个动态下标怎么加进地址（[`ISel::gep_index`]：aarch64 `add x, x, w, lsl #s`、riscv
//! `slli` + `add`、x86 `lea [b + i·s]`）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, ValueId, Context};
use mlirformat::dialects::llvm;

use super::{ISel, ISelTarget, Select, SelectRule};
use crate::RuleTable;
use crate::layout::LlvmTy;

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr：常量下标（含结构体字段偏移）合成一个常量偏移，动态下标按元素大小逐个加进基址
impl<'a> Select<'a> for llvm::GEPOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let r = self;
        let AttrData::Type(t) = ctx.attr_data(r.elem_type) else { return false };
        let Some(elem) = E::layout_ty(*t) else { return false };
        let Some(raw) = r.raw_constant_indices.dense_ints().and_then(|xs| xs.into_iter().map(|x| x.as_i64()).collect::<Option<Vec<i64>>>()) else { return false };

        // 常量偏移，以及（动态下标，元素大小）
        let mut off: i64 = 0;
        let mut terms: Vec<(ValueId, i64)> = Vec::new();
        let mut dynamic = r.dynamic_indices.iter();
        let mut cur = &elem;
        for (i, &k) in raw.iter().enumerate() {
            let idx = if k == DYNAMIC {
                let Some(&v) = dynamic.next() else { return false };
                e.const_int(ctx, v).map_or(Err(v), Ok)
            } else {
                Ok(k)
            };
            let (scale, next) = if i == 0 {
                (cur.size() as i64, cur)
            } else if let LlvmTy::Struct { .. } = cur {
                // 结构体字段的下标必须是常量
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
            if scale == 0 {
                continue;
            }
            let Some(a) = e.gep_index(acc, v, scale) else { return false };
            acc = a;
        }
        if off != 0 {
            acc = e.add_imm(acc, off);
        }
        e.replace(op, &[acc]);
        true
    }
}

/// llvm.load：两倍寄存器宽的两次读（`wide.rs`）；否则目标的种类、地址、读，原子序的屏障在前后
impl<'a> Select<'a> for llvm::LoadOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let r = self;
        if super::wide::wide_load(ctx, e, op, r) {
            return true;
        }
        let Some(k) = E::mem_kind(r.res, true) else { return false };
        let sext = e.load_sext_only(op);
        let Some(p) = e.get(r.addr) else { return false };
        if let Some(v) = e.load_ordered(k, p, r.ordering, sext) {
            e.replace(op, &[v]);
            return true;
        }
        e.mem_fence(r.ordering, r.syncscope, true, false);
        let a = e.addr(p, k);
        let v = e.load(k, &a, sext);
        e.mem_fence(r.ordering, r.syncscope, true, true);
        e.replace(op, &[v]);
        true
    }
}

/// llvm.store：同 [`llvm::LoadOp`]
impl<'a> Select<'a> for llvm::StoreOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let r = self;
        if super::wide::wide_store(ctx, e, op, r) {
            return true;
        }
        let Some(k) = E::mem_kind(e.rw().ssa().value(r.value).ty(), false) else { return false };
        let (Some(d), Some(p)) = (e.get(r.value), e.get(r.addr)) else { return false };
        if e.store_ordered(k, p, r.ordering, d) {
            e.rw().erase(op);
            return true;
        }
        e.mem_fence(r.ordering, r.syncscope, false, false);
        let a = e.addr(p, k);
        e.store(k, &a, d);
        e.mem_fence(r.ordering, r.syncscope, false, true);
        e.rw().erase(op);
        true
    }
}

/// llvm.mlir.addressof：全局符号的地址（目标的 [`ISel::symbol_addr`]）
impl<'a> Select<'a> for llvm::AddressOfOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let AttrData::SymbolRef(path) = ctx.attr_data(self.global_name) else { return false };
        let Some(name) = path.last() else { return false };
        if e.addr_of_skip(op) {
            return false;
        }
        let v = e.symbol_addr(ctx.sym_str(*name));
        e.replace(op, &[v]);
        true
    }
}

/// llvm.fence：单线程作用域（`atomic_signal_fence`）不出指令，否则目标的屏障
impl<'a> Select<'a> for llvm::FenceOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let single = matches!(self.syncscope.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if &*lit == "singlethread");
        if !single {
            e.atomic_fence(self.ordering);
        }
        e.rw().erase(op);
        true
    }
}

/// llvm.atomicrmw：目标做不了的运算不转
impl<'a> Select<'a> for llvm::AtomicRMWOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        E::rmw_supported(self.bin_op) && e.atomic_rmw(op, self)
    }
}

/// llvm.cmpxchg
impl<'a> Select<'a> for llvm::AtomicCmpXchgOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        e.cmpxchg(op, self)
    }
}

/// 原子操作的公共选法登记（fence、atomicrmw、cmpxchg）
pub(crate) fn register_atomic<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::FenceOp>::new(target)).add(SelectRule::<T, llvm::AtomicRMWOp>::new(target)).add(SelectRule::<T, llvm::AtomicCmpXchgOp>::new(target));
}

/// 访存的公共选法登记（getelementptr、load、store、addressof）
pub(crate) fn register_mem<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::GEPOp>::new(target)).add(SelectRule::<T, llvm::LoadOp>::new(target)).add(SelectRule::<T, llvm::StoreOp>::new(target)).add(SelectRule::<T, llvm::AddressOfOp>::new(target));
}

//! `ScalarReplacementOfAggregates`（`llvm-sroa`，mliruno 专有；上游 mlir 的 `sroa` 按类型的字段拆，与这里不同）：把栈上的 `llvm.alloca` 按访问到的字节区间拆成若干小槽（同 LLVM 的 SROA：
//! 按切片分区，不按类型的字段拆），拆出来的槽多半能再被 `mem2reg` 提升成 SSA 值。
//!
//! 1. 收集：从 `alloca` 出发顺着常量偏移的 `getelementptr` 走，每个使用都要是下面之一，否则整个 `alloca` 不动：
//!    - 非 volatile、非原子的 `llvm.load` / `llvm.store`（标量类型；存进去的不能是槽的地址本身）——不可拆的切片；
//!    - 长度为常量的 `llvm.intr.memcpy` / `memmove` / `memset`，或调 C 库同名函数（结果没人用）——可拆的切片；
//!      复制的两边不能都在同一个 `alloca` 里。
//! 2. 分区：重叠的不可拆切片并成一块；其余只被可拆切片碰到的字节按块之间的空隙各成一段。都没碰到的字节不要。
//! 3. 每个分区一个新的 `alloca`（建在原来的位置）：分区里的读写都正好覆盖整个分区、类型能互相转换（同宽的整数 / 浮点 /
//!    指针，经 `bitcast` / `ptrtoint` / `inttoptr`）时用它们的类型（类型不一样时用同宽的整数），只被复制 / 填充碰到的
//!    1、2、4、8、16 字节的分区用同宽的整数；否则是字节数组，读写改成指向新槽内的偏移。
//! 4. 复制 / 填充按分区切开：整个覆盖有类型分区的复制换成一读一写（另一边按 1 字节对齐），常量字节的填充换成写常量；
//!    其余换成长度更短的 `llvm.intr.memcpy` / `memset`。
//! 5. 删掉原来的 `getelementptr` 与 `alloca`。整个 `alloca` 只有一个分区、拆了也不会更好的不动。拆出来的槽之间的复制
//!    会在下一轮里接着拆，pass 内反复做到不再变化。
//!
//! 指针的宽度不在 IR 里（没有数据布局），由类型参数给（`ScalarReplacementOfAggregates::<P64>` / `<P32>`，uno-opt 选项 `ptr-bits`，缺省 64）。

use core::marker::PhantomData;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::consts::ConstQuery;
use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::{Build, LlvmTy};
use crate::alias::{uses_of, LlvmLayout, UseKind, P64, PtrWidth};
use crate::{Pass, PassCx, PassError};

/// 一个分区最多这么多字节（再大的 `alloca` 不拆：按字节记覆盖情况）
const MAX_BYTES: u64 = 1 << 16;

/// 反复拆的轮数上限
const MAX_ROUNDS: usize = 8;

/// 栈上聚合的标量替换；指针宽度是类型参数（[`P64`] / [`P32`]）
pub struct ScalarReplacementOfAggregates<P = P64> {
    width: PhantomData<fn() -> P>,
    /// 试验开关 MLIRUNO_EXP_SROA8：只被复制碰到的段按 8 字节切成 i64（曾有的按 16 字节切成 i128 的 SROA16 已删：i128 片要靠
    /// 寄存器对搬，m1 里让 json 慢了 13%）
    sroa8: bool,
    /// 试验开关 MLIRUNO_EXP_PRESPLIT64：[`presplit`] 也拆 64 位的读写对（见那里）
    presplit64: bool,
    /// 试验开关 MLIRUNO_EXP_SROAPTR：指针与同宽整数混着读写的分区定成指针类型（见 [`Self::partition`]）
    sroaptr: bool,
}

impl<P> Default for ScalarReplacementOfAggregates<P> {
    fn default() -> Self {
        Self {
            width: PhantomData,
            sroa8: std::env::var_os("MLIRUNO_EXP_SROA8").is_some(),
            presplit64: std::env::var_os("MLIRUNO_EXP_PRESPLIT64").is_some(),
            sroaptr: std::env::var_os("MLIRUNO_EXP_SROAPTR").is_some(),
        }
    }
}

impl<P> ScalarReplacementOfAggregates<P> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<P: PtrWidth> Pass for ScalarReplacementOfAggregates<P> {
    fn name(&self) -> &str {
        "llvm-sroa"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        for _ in 0..MAX_ROUNDS {
            retype_copies::<P>(ssa, op);
            presplit(cx, ssa, op, if self.presplit64 { 64 } else { 128 });
            presplit_pieces(cx, ssa, op);
            let allocas: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
            let mut changed = false;
            for a in allocas {
                if ssa.op(a).exists() {
                    changed |= self.split(cx, ssa, a);
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }
}


/// 地址 `p`（落在 alloca 上、常量偏移）起 `bits` 位的这一段里，槽上有比它窄的读写
fn narrower_within(ssa: &SsaCfg<'_>, p: ValueId, bits: u32) -> bool {
    let Some(root) = crate::alias::root_alloca(ssa, p) else { return false };
    let (_, off) = crate::alias::decompose(ssa, p);
    let end = off + i64::from(bits / 8);
    uses_of(ssa, ssa.op(root).result(0), &LlvmLayout::<P64>::new()).iter().any(|u| {
        let (UseKind::Load { ty, .. } | UseKind::Store { ty, .. }) = &u.kind else { return false };
        let Some(at) = u.off else { return false };
        let Some(n) = type_size::<P64>(ty) else { return false };
        n * 8 < u64::from(bits) && at >= off && at + n as i64 <= end
    })
}

/// 槽 `alloca`（经 gep）上的读写都是整数（没有向量 / 浮点 / 指针）
fn int_only(ssa: &SsaCfg<'_>, alloca: OpId) -> bool {
    uses_of(ssa, ssa.op(alloca).result(0), &LlvmLayout::<P64>::new()).iter().all(|u| match &u.kind {
        UseKind::Load { ty, .. } | UseKind::Store { ty, .. } => matches!(ty, Type::Integer { .. }),
        _ => true,
    })
}

/// 槽 `alloca`（经 gep）上有没有比 `bits` 位窄的读写
fn has_narrower(ssa: &SsaCfg<'_>, alloca: OpId, bits: u32) -> bool {
    let width = |t: &Type<'_>| match t {
        Type::Integer { width, .. } => Some(*width),
        Type::Float(_) => Some(64),
        _ => None,
    };
    uses_of(ssa, ssa.op(alloca).result(0), &LlvmLayout::<P64>::new()).iter().any(|u| match &u.kind {
        UseKind::Load { ty, .. } | UseKind::Store { ty, .. } => width(ty).is_some_and(|w| w < bits),
        _ => false,
    })
}

/// 槽（经常量偏移的 gep 追到 alloca）在偏移 `off` 处按 `size` 字节的整向量读写过时，那个向量类型
fn vector_at<P: PtrWidth>(ssa: &SsaCfg<'_>, p: ValueId, size: u64) -> Option<Type<'static>> {
    let (base, off) = crate::alias::decompose(ssa, p);
    let root = crate::alias::root_alloca(ssa, base)?;
    let l = LlvmLayout::<P>::new();
    uses_of(ssa, ssa.op(root).result(0), &l).into_iter().find_map(|u| match u.kind {
        UseKind::Load { ty, .. } | UseKind::Store { ty, .. }
            if u.off == Some(off) && crate::alias::fixed_vector(&ty).is_some() && crate::alias::size_of(&l, &ty) == Some(size) =>
        {
            Some(ty)
        }
        _ => None,
    })
}

/// 只当拷贝用的整数读（结果只作 store 写入的值）改成槽上同宽的向量类型：rustc 后端把 16 字节的 NEON 值
/// （uint64x2_t 等）按 i128 读出写进别的槽，槽里别处按向量读写——同一个分区里向量与 i128 混着，分区定不了类型
/// （选指令没有 i128 ⇄ 向量的 bitcast），槽就提升不了（xxh3 的 accumulate_512_neon 里 22 个 16 字节槽）。拷贝的值
/// 用什么类型都一样，换成向量后两边的槽都只剩向量读写
///
/// 每个槽上的向量读写按槽缓存（[`VectorUses`]）：原来每条读都对它的槽 `uses_of` 一遍，槽上访问多时是读数 × 用处数
/// （hir-ty 的 intern::symbol::prefill 8.8 万 op，SROA 一个函数 96 s，采样里 vector_at → uses_of 占三分之一）
fn retype_copies<P: PtrWidth>(ssa: &mut SsaCfg<'_>, root: OpId) {
    let mut cache = VectorUses::default();
    let loads: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<llvm::LoadOp>()).collect();
    for lo in loads {
        let Some(l) = ssa.op(lo).get::<llvm::LoadOp>() else { continue };
        let Type::Integer { width, .. } = *ssa.interners().legacy_type(l.res) else { continue };
        if width % 8 != 0 || width < 64 || l.volatile_ || l.ordering.is_some() {
            continue;
        }
        let r = ssa.op(lo).result(0);
        let uses = ssa.value(r).uses();
        if uses.is_empty() {
            continue;
        }
        let stores: Option<Vec<ValueId>> = uses
            .iter()
            .map(|u| ssa.op(u.op).get::<llvm::StoreOp>().filter(|st| st.value == r && st.addr != r && !st.volatile_ && st.ordering.is_none()).map(|st| st.addr))
            .collect();
        let Some(dsts) = stores else { continue };
        let size = u64::from(width / 8);
        let Some(vt) = cache.at::<P>(ssa, l.addr, size).or_else(|| dsts.iter().find_map(|&d| cache.at::<P>(ssa, d, size))) else { continue };
        // 这条读、它写去的那几处的访问类型都变成向量：相关槽的缓存作废
        for p in core::iter::once(l.addr).chain(dsts.iter().copied()) {
            if let Some(a) = crate::alias::root_alloca(ssa, crate::alias::decompose(ssa, p).0) {
                cache.slots.remove(&a);
            }
        }
        let h_res = ssa.interners().legacy_ty(&vt);
        let new = llvm::LoadOp { res: h_res, ..l };
        ssa.op_mut(lo).update(&new).expect("同一个 op");
    }
}

/// 槽 → 它上面的向量读写（相对槽的偏移、类型、字节数），按 `uses_of` 的次序；[`vector_at`] 的缓存版
#[derive(Default)]
struct VectorUses {
    slots: mlircontext::IdMap<OpId, Vec<(Option<i64>, Type<'static>, Option<u64>)>>,
}

impl VectorUses {
    /// 同 [`vector_at`]
    fn at<P: PtrWidth>(&mut self, ssa: &SsaCfg<'_>, p: ValueId, size: u64) -> Option<Type<'static>> {
        let (base, off) = crate::alias::decompose(ssa, p);
        let root = crate::alias::root_alloca(ssa, base)?;
        let l = LlvmLayout::<P>::new();
        let list = self.slots.entry(root).or_insert_with(|| {
            uses_of(ssa, ssa.op(root).result(0), &l)
                .into_iter()
                .filter_map(|u| match u.kind {
                    UseKind::Load { ty, .. } | UseKind::Store { ty, .. } if crate::alias::fixed_vector(&ty).is_some() => {
                        let n = crate::alias::size_of(&l, &ty);
                        Some((u.off, ty, n))
                    }
                    _ => None,
                })
                .collect()
        });
        list.iter().find(|(o, _, n)| *o == Some(off) && *n == Some(size)).map(|(_, t, _)| t.clone())
    }
}

/// 预拆分（同 LLVM SROA 的 load / store 预拆分）：`i128` 及更宽的整数 load 只被一个 store 用、中间没有写内存、
/// 至少一边地址落在 alloca 上且那个槽上有更窄的读写时，换成等长的复制——复制是可拆的切片，接下来按 alloca 那边的分区
/// 拆成窄的读写（否则整块读写跨过几个分区，槽就拆不开）。两边都是 alloca 用 `memcpy`；另一边是别处的内存（hex 的
/// GenericShunt 把 Option<Result<u8, FromHexError>> 整块写进 `*residual`）用 `memmove`，不需要证两边不重叠
///
/// `min`：拆的最小位宽（128；开关 MLIRUNO_EXP_PRESPLIT64 时 64）。sha1_smol 的 u32x4 按调用约定以两个 i64 传，内联后
/// `store (load i64 %arg0), %slot` 一次写两个字，0..8 并成一个分区、整个槽按 i64 加宽，每轮多出取高半 / extr
fn presplit(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, min: u32) {
    let loads: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<llvm::LoadOp>()).collect();
    for lo in loads {
        let Some(l) = ssa.op(lo).get::<llvm::LoadOp>() else { continue };
        let Type::Integer { width, .. } = *ssa.interners().legacy_type(l.res) else { continue };
        if width < min || width % 8 != 0 || l.volatile_ || l.ordering.is_some() {
            continue;
        }
        let r = ssa.op(lo).result(0);
        let [u] = ssa.value(r).uses() else { continue };
        let so = u.op;
        let Some(st) = ssa.op(so).get::<llvm::StoreOp>() else { continue };
        if st.value != r || st.addr == r || st.volatile_ || st.ordering.is_some() || ssa.op(so).parent_block() != ssa.op(lo).parent_block() {
            continue;
        }
        let (src, dst) = (crate::alias::root_alloca(ssa, l.addr), crate::alias::root_alloca(ssa, st.addr));
        if !src.is_some_and(|a| has_narrower(ssa, a, width)) && !dst.is_some_and(|a| has_narrower(ssa, a, width)) {
            continue;
        }
        // 窄于 128 位（PRESPLIT64）：两边的槽都只有整数读写。zmij 的 write_exp_float_simd_32 先整块写 vector<16xi8> 再读前
        // 8 字节，原来整个槽升成向量；换成部分复制后升不成，带着向量元素类型的 alloca 留到选指令（`llvm.alloca` 没能转换）
        if width < 128 && [src, dst].into_iter().flatten().any(|a| !int_only(ssa, a)) {
            continue;
        }
        // 窄于 128 位：只在这次读写覆盖的那一段里本身有更窄的读写时拆（同 LLVM：读写横跨已有分区的边界才预拆）。槽上别处有
        // 窄读写不算——a87：rem_pio2_large +222、miniz decompress +127，8 字节的整块搬运被切成两个 i32
        if width < 128 && !narrower_within(ssa, l.addr, width) && !narrower_within(ssa, st.addr, width) {
            continue;
        }
        let both = src.is_some() && dst.is_some();
        // 复制放在哪：读与写之间不能写内存。放在写处（原来的做法）要中间没有源槽的 lifetime.end（否则读到已结束生命期的槽，
        // b64 的 sret 槽）；放在读处要中间不读目的槽、没有目的槽的 lifetime 标记（rustc 常在写之前 lifetime.start 目的槽）、
        // 目的地址在读之前已算好。两处都不行就不做
        let in_root = |v: ValueId, root: Option<OpId>| root.is_none() || crate::alias::root_alloca(ssa, v) == root;
        let (mut writes, mut src_end, mut dst_touch) = (false, false, false);
        let mut at = ssa.op(lo).next();
        while let Some(o) = at {
            if o == so {
                break;
            }
            let x = ssa.op(o);
            let name = x.name();
            // 写到别的栈槽（两边都是 alloca 时，与它们都不是同一个）不重叠，不挡（sha256 的 compress256：
            // `load %a; load %b; store → %c; store → %d`，第二对之间夹着第一对的写，原来一律当挡路）
            let other_slot = name == "llvm.store"
                && src.is_some()
                && dst.is_some()
                && x.get::<llvm::StoreOp>().is_some_and(|w| {
                    let r = crate::alias::root_alloca(ssa, w.addr);
                    r.is_some() && r != src && r != dst
                });
            if (name == "llvm.store" && !other_slot) || name == "llvm.call" || name.starts_with("llvm.intr.mem") {
                writes = true;
                break;
            }
            if name.starts_with("llvm.intr.lifetime") {
                let p = x.operands().first().copied();
                if name.ends_with(".end") && p.is_some_and(|p| in_root(p, src)) {
                    src_end = true;
                }
                // lifetime 标记只对 alloca：目的不是栈槽（sret 参数等）时碰不到它
                if dst.is_some() && p.is_some_and(|p| in_root(p, dst)) {
                    dst_touch = true;
                }
            }
            if x.get::<llvm::LoadOp>().is_some_and(|l| in_root(l.addr, dst)) {
                dst_touch = true;
            }
            at = x.next();
        }
        if writes || at != Some(so) {
            continue;
        }
        let late = |v: ValueId| ssa.value(v).defining_op().filter(|&d| ssa.op(d).parent_block() == ssa.op(lo).parent_block() && ssa.op(lo).is_before(d));
        let addr_def = late(st.addr);
        // 目的地址在读之后才算、但它是操作数都在读之前就有的 `getelementptr`（b64 decode 的 `gep %arg0[8]`：sret 槽里
        // Err 的位置）：挪到读之前再把复制放在读处
        let movable_gep = addr_def.filter(|&d| ssa.op(d).is::<llvm::GEPOp>() && ssa.op(d).operands().iter().all(|&v| late(v).is_none()));
        let place = if !src_end {
            At::Before(so)
        } else if !dst_touch && (addr_def.is_none() || movable_gep.is_some()) {
            if let Some(g) = movable_gep {
                ssa.op_mut(g).detach();
                ssa.op_mut(g).insert(At::Before(lo));
            }
            At::Before(lo)
        } else {
            continue;
        };
        let mut b = Build::new(ssa, cx.dialects());
        let n = int64(&mut b, i64::from(width / 8), place);
        if both {
            b.op(&llvm::MemcpyOp { dst: st.addr, src: l.addr, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, place);
        } else {
            b.op(&llvm::MemmoveOp { dst: st.addr, src: l.addr, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, place);
        }
        ssa.op_mut(so).erase();
        ssa.op_mut(lo).erase();
    }
}

/// 预拆分的后备（同 LLVM SROA presplitLoadsAndStores 的做法）：[`presplit`] 换成整段复制的条件不满足——读被几个写用、
/// 读写不在同一块、中间有写内存——时，`i128` 及更宽（64 位的整数倍）的整数读只被整值写走（每个用处都是 `store` 它、
/// 不当地址）、且源槽或某个目的槽上有更窄的读写时，就地拆：读在原处拆成几个 `i64` 读，每个写在原处拆成几个 `i64` 写
/// （偏移 0、8、…）。一宽读、一宽写与逐段读、逐段写语义相同，不用证中间没有写。拆开后槽按 8 字节分区、能被提升。
/// json serialize 环里 16 字节的局部聚合：偏移 0 写指针、8 写 i64，整个按 i128 读出写进另外两个槽（经整数中转的复制），
/// 原来整块读跨过两个分区、槽拆不开，每圈在内存里来回写读
fn presplit_pieces(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId) {
    let loads: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<llvm::LoadOp>()).collect();
    for lo in loads {
        if !ssa.op(lo).exists() {
            continue;
        }
        let Some(l) = ssa.op(lo).get::<llvm::LoadOp>() else { continue };
        let Type::Integer { width, .. } = *ssa.interners().legacy_type(l.res) else { continue };
        if width < 128 || width % 64 != 0 || l.volatile_ || l.ordering.is_some() {
            continue;
        }
        let r = ssa.op(lo).result(0);
        let stores: Vec<OpId> = ssa.value(r).uses().iter().map(|u| u.op).collect();
        if stores.is_empty()
            || !stores.iter().all(|&so| ssa.op(so).get::<llvm::StoreOp>().is_some_and(|st| st.value == r && st.addr != r && !st.volatile_ && st.ordering.is_none()))
        {
            continue;
        }
        let narrow = |v: ValueId| crate::alias::root_alloca(ssa, v).is_some_and(|a| has_narrower(ssa, a, width));
        if !narrow(l.addr) && !stores.iter().any(|&so| ssa.op(so).get::<llvm::StoreOp>().is_some_and(|st| narrow(st.addr))) {
            continue;
        }
        let la = align_of(&l.alignment).unwrap_or(1);
        let addr = l.addr;
        let n = u64::from(width / 64);
        let mut b = Build::new(ssa, cx.dialects());
        let parts: Vec<ValueId> = (0..n)
            .map(|k| {
                let p = offset(&mut b, addr, 8 * k, At::Before(lo));
                b.value(&llvm::LoadOp { addr: p, alignment: align_attr(la.min(low_bit(8 * k).max(1))), res: mlircontext::Ty::I64, ..Default::default() }, At::Before(lo))
            })
            .collect();
        for so in stores {
            let Some(st) = b.ssa.op(so).get::<llvm::StoreOp>() else { continue };
            let sa = align_of(&st.alignment).unwrap_or(1);
            for (k, &v) in parts.iter().enumerate() {
                let d = 8 * k as u64;
                let p = offset(&mut b, st.addr, d, At::Before(so));
                b.op(&llvm::StoreOp { value: v, addr: p, alignment: align_attr(sa.min(low_bit(d).max(1))), ..Default::default() }, At::Before(so));
            }
            b.ssa.op_mut(so).erase();
        }
        b.ssa.op_mut(lo).erase();
    }
}

/// 槽的一个使用
#[derive(Debug, Clone)]
enum Access {
    /// 读：`op` 在偏移 `off` 读出类型 `ty`
    Load { op: OpId, off: u64, ty: Type<'static> },
    /// 写
    Store { op: OpId, off: u64, ty: Type<'static> },
    /// 复制：槽里 `[off, off+len)` 是目的（`dst`）或源，另一边是 `other`
    Copy { op: OpId, off: u64, len: u64, dst: bool, other: ValueId },
    /// 填充：字节 `byte`（常量）或 `val`（`i8` 值）
    Set { op: OpId, off: u64, len: u64, val: Fill },
    /// 下标不是常量的 `getelementptr`（`op`，`inbounds nuw`：只往高处走、不出槽）：从基址的偏移 `off` 到槽尾 `len` 字节
    /// 整段不拆、留在内存（新槽是字节数组），gep 改到新槽上，经它的读写不动（stride_load 的数组 IntoIter：
    /// start / end 照样拆出去提升，只 data 留内存，同 LLVM 凭 nuw 判它们不重叠）
    Dyn { op: OpId, off: u64, len: u64 },
    /// 槽本身作直接调用的实参，调用点上那个参数标了 `llvm.nocapture`：不参与分区；
    /// 拆的时候原槽留下给调用用，调用前把各分区写回原槽、调用后读回来（调用之外没人碰原槽）
    Call { op: OpId },
}

/// 填充的字节
#[derive(Debug, Clone, Copy)]
enum Fill {
    Const(u8),
    Value(ValueId),
}

impl Access {
    fn op(&self) -> OpId {
        match *self {
            Self::Load { op, .. } | Self::Store { op, .. } | Self::Copy { op, .. } | Self::Set { op, .. } | Self::Dyn { op, .. } | Self::Call { op } => op,
        }
    }

    /// 碰到的字节区间与可不可拆
    fn range<P: PtrWidth>(&self) -> Option<(u64, u64, bool)> {
        match self {
            Self::Load { off, ty, .. } | Self::Store { off, ty, .. } => Some((*off, off + type_size::<P>(ty)?, false)),
            Self::Copy { off, len, .. } | Self::Set { off, len, .. } => Some((*off, off + len, true)),
            Self::Dyn { off, len, .. } => Some((*off, off + len, false)),
            Self::Call { .. } => None,
        }
    }
}

/// 一个分区
#[derive(Debug, Clone)]
struct Part {
    start: u64,
    end: u64,
    /// 有类型的分区：读写都按它（否则是字节数组）
    ty: Option<Type<'static>>,
    /// 新的槽
    ptr: Option<ValueId>,
    /// 新槽的对齐
    align: u64,
}

/// 对齐属性的值
fn align_of(a: &Option<Attribute<'_>>) -> Option<u64> {
    a.as_ref().and_then(Attribute::as_i64).map(|x| x as u64)
}

/// 对齐属性
fn align_attr(a: u64) -> Option<Attribute<'static>> {
    Some(Attribute::of_int(a as i128, Type::int(64)))
}

/// `x` 整除的最大 2 的幂（0 为无穷）
fn low_bit(x: u64) -> u64 {
    if x == 0 { u64::MAX } else { 1 << x.trailing_zeros() }
}



/// `getelementptr` 带 `inbounds` 与 `nuw`：结果不出所在的分配、只比基址高（下标不是常量也到不了基址之前）
fn gep_nuw_inbounds(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let Some(g) = ssa.op(o).get::<llvm::GEPOp>() else { return false };
    let bits = g.no_wrap_flags.as_ref().and_then(Attribute::as_i64).unwrap_or(0);
    // 位：inbounds_flag = 1、nusw = 2、nuw = 4
    bits & 1 != 0 && bits & 4 != 0
}

/// 分区类型的种类：整数（位宽）、浮点、指针、固定长度向量
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Int(u32),
    Float,
    Ptr,
    Vec,
}

/// 读写的字节数（含固定长度向量）
fn type_size<P: PtrWidth>(t: &Type<'_>) -> Option<u64> {
    crate::alias::size_of(&LlvmLayout::<P>::new(), t)
}

fn kind<P: PtrWidth>(t: &Type<'_>) -> Option<Kind> {
    if crate::alias::fixed_vector(t).is_some() {
        return type_size::<P>(t).map(|_| Kind::Vec);
    }
    match LlvmTy::of_xlen::<P>(t)? {
        LlvmTy::Int(w) => Some(Kind::Int(w)),
        LlvmTy::Half | LlvmTy::F32 | LlvmTy::F64 => Some(Kind::Float),
        LlvmTy::Ptr | LlvmTy::Ptr32 => Some(Kind::Ptr),
        _ => None,
    }
}

/// 类型 `t` 能当作 `len` 字节的分区类型（与别的同宽标量互转）
fn fits<P: PtrWidth>(t: &Type<'_>, len: u64) -> bool {
    match kind::<P>(t) {
        Some(Kind::Int(w)) => u64::from(w) == len * 8,
        Some(_) => type_size::<P>(t) == Some(len),
        None => false,
    }
}

impl<P: PtrWidth> ScalarReplacementOfAggregates<P> {
    /// 收集槽 `slot`（`size` 字节）的全部使用与经过的 `getelementptr`；有不认识的使用为 `None`
    /// 槽的读写、要删的 gep、落在槽上的 `lifetime.start` / `lifetime.end`（不挡分区，同 LLVM SROA 的
    /// `isa<LifetimeIntrinsic>`；拆的时候删掉，拆不动的槽保留给栈着色 `llvm-stack-coloring`）
    fn collect(&self, ssa: &SsaCfg<'_>, slot: ValueId, size: u64) -> Option<(Vec<Access>, Vec<OpId>, Vec<OpId>)> {
        let layout = LlvmLayout::<P>::new();
        let mut accs = Vec::new();
        let mut geps = Vec::new();
        let mut marks = Vec::new();
        // 经过下标不是常量的 gep（[`Access::Dyn`]）派生的地址：只许作读写的地址、或接着经 `inbounds nuw` 的 gep
        let mut dyn_ptrs: Vec<ValueId> = Vec::new();
        for u in uses_of(ssa, slot, &layout) {
            let o = u.op;
            if dyn_ptrs.contains(&u.ptr) {
                match u.kind {
                    UseKind::Gep if gep_nuw_inbounds(ssa, o) => dyn_ptrs.push(ssa.op(o).result(0)),
                    UseKind::Load { volatile: false, .. } | UseKind::Store { volatile: false, .. } => {}
                    _ => return None,
                }
                continue;
            }
            let at = |len: u64| -> Option<u64> {
                let off = u64::try_from(u.off?).ok()?;
                (off.checked_add(len)? <= size).then_some(off)
            };
            match u.kind {
                UseKind::Lifetime => marks.push(o),
                UseKind::Gep => {
                    // 下标要是常量（偏移算得出）；不是常量时要 `inbounds nuw`，从基址到槽尾整段留在内存
                    if crate::alias::gep_offset(ssa, &ssa.op(o).get::<llvm::GEPOp>()?, &layout).is_some() {
                        geps.push(o);
                    } else {
                        if !gep_nuw_inbounds(ssa, o) {
                            return None;
                        }
                        let off = at(0)?;
                        if off >= size {
                            return None;
                        }
                        accs.push(Access::Dyn { op: o, off, len: size - off });
                        dyn_ptrs.push(ssa.op(o).result(0));
                    }
                }
                UseKind::Load { ty, volatile: false } => {
                    kind::<P>(&ty)?;
                    accs.push(Access::Load { op: o, off: at(type_size::<P>(&ty)?)?, ty });
                }
                UseKind::Store { ty, volatile: false } => {
                    kind::<P>(&ty)?;
                    accs.push(Access::Store { op: o, off: at(type_size::<P>(&ty)?)?, ty });
                }
                UseKind::Copy { dst, other, len, volatile: false, call: false, .. } => {
                    let len = ssa.const_int(len)?.as_u64()?;
                    accs.push(Access::Copy { op: o, off: at(len)?, len, dst, other });
                }
                UseKind::Set { val, len, volatile: false, call: false } => {
                    let len = ssa.const_int(len)?.as_u64()?;
                    let val = match val {
                        Ok(b) => Fill::Const(b),
                        Err(x) => match ssa.const_int(x) {
                            Some(b) => Fill::Const(u8::try_from(b.trunc(8).unsigned()).ok()?),
                            None => Fill::Value(x),
                        },
                    };
                    accs.push(Access::Set { op: o, off: at(len)?, len, val });
                }
                UseKind::Other if u.ptr == slot => {
                    let c = ssa.op(o).get::<llvm::CallOp>()?;
                    let at: Vec<usize> = c.callee_operands.iter().enumerate().filter(|&(_, &x)| x == slot).map(|(i, _)| i).collect();
                    if at.is_empty() || !at.iter().all(|&i| crate::alias::arg_has(&c.arg_attrs, i, "llvm.nocapture")) {
                        return None;
                    }
                    if !accs.iter().any(|a| matches!(a, Access::Call { op } if *op == o)) {
                        accs.push(Access::Call { op: o });
                    }
                }
                _ => return None,
            }
        }
        // 两边都在本槽里的复制
        let mut copies: Vec<OpId> = accs.iter().filter(|a| matches!(a, Access::Copy { .. })).map(Access::op).collect();
        copies.sort_unstable();
        if copies.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        Some((accs, geps, marks))
    }

    /// 分区：重叠的不可拆切片并块，其余被碰到的字节按块间的空隙成段
    fn partition(&self, accs: &[Access], size: u64) -> Option<Vec<Part>> {
        let mut fixed: Vec<(u64, u64)> = Vec::new();
        let mut covered = vec![false; size as usize];
        for a in accs {
            if matches!(a, Access::Call { .. }) {
                continue;
            }
            let (s, e, splittable) = a.range::<P>()?;
            if !splittable && e > s {
                fixed.push((s, e));
            }
            for b in &mut covered[s as usize..e as usize] {
                *b = true;
            }
        }
        fixed.sort_unstable();
        let mut blocks: Vec<(u64, u64)> = Vec::new();
        for (s, e) in fixed {
            match blocks.last_mut() {
                Some(last) if s < last.1 => last.1 = last.1.max(e),
                _ => blocks.push((s, e)),
            }
        }
        let mut parts = Vec::new();
        let mut at = 0u64;
        let sroa8 = self.sroa8;
        let push_runs = |from: u64, to: u64, parts: &mut Vec<Part>| {
            let mut i = from;
            while i < to {
                if !covered[i as usize] {
                    i += 1;
                    continue;
                }
                let s = i;
                while i < to && covered[i as usize] {
                    i += 1;
                }
                let len = i - s;
                // 验证中（MLIRUNO_EXP_SROA8）：只被复制碰到的一段按 8 字节切成 i64、之后 mem2reg 进寄存器（同 LLVM SROA 把只被整块
                // 复制的临时槽拆成寄存器值）：json BTreeMap::insert 的 32 字节 Value 在五六个栈槽之间倒手（曾试过按 16 字节切成
                // i128 的 SROA16，memcpy 41 → 15 条，但 i128 靠寄存器对搬，时间反而慢 13%，已删）
                // 只切 24 / 32 字节的段（String、serde_json::Value）：16 字节的（xxh3 按 u128 / 向量读写的）拆成两个 i64、
                // 64 / 128 字节的累加数组切开都整片溢出（a82 / a83：xxh3 各函数 +450..+900 条）
                if sroa8 && matches!(len, 24 | 32) {
                    let mut c = s;
                    while c < i {
                        parts.push(Part { start: c, end: c + 8, ty: None, ptr: None, align: 1 });
                        c += 8;
                    }
                    continue;
                }
                parts.push(Part { start: s, end: i, ty: None, ptr: None, align: 1 });
            }
        };
        for &(s, e) in &blocks {
            push_runs(at, s, &mut parts);
            parts.push(Part { start: s, end: e, ty: None, ptr: None, align: 1 });
            at = e;
        }
        push_runs(at, size, &mut parts);
        // 分区的类型
        for p in &mut parts {
            let len = p.end - p.start;
            let mut tys: Vec<&Type<'static>> = Vec::new();
            let mut exact = true;
            // 整数加宽（同 LLVM SROA）：分区 ≤ 8 字节、读写都是落在分区里的整数时整个分区当一个整数，窄的读写移位 / 掩码
            let mut widen = matches!(len, 2 | 4 | 8);
            if accs.iter().any(|a| matches!(a, Access::Dyn { off, len, .. } if *off < p.end && p.start < off + len)) {
                p.ty = None;
                continue;
            }
            for a in accs {
                let (Access::Load { off, ty, .. } | Access::Store { off, ty, .. }) = a else { continue };
                let n = type_size::<P>(ty)?;
                if *off >= p.end || off + n <= p.start {
                    continue;
                }
                exact &= *off == p.start && off + n == p.end && fits::<P>(ty, len);
                widen &= *off >= p.start && off + n <= p.end && matches!(kind::<P>(ty), Some(Kind::Int(w)) if u64::from(w) == n * 8);
                tys.push(ty);
            }
            let lanes = if exact { None } else { lane_vector::<P>(accs, p, &tys) };
            p.ty = if let Some(v) = lanes {
                // 整向量读写之外只有按道对齐、道类型的标量读写（xxh3 收尾按 u64 读 acc[i]）：分区取向量类型，标量经
                // extractelement / insertelement（同 LLVM SROA 的向量分区）
                Some(v)
            } else if !exact {
                widen.then(|| Type::int(len as u32 * 8))
            } else if tys.is_empty() {
                matches!(len, 1 | 2 | 4 | 8 | 16).then(|| Type::int(len as u32 * 8))
            } else if tys.iter().all(|t| *t == tys[0]) {
                Some(tys[0].clone())
            } else if tys.iter().all(|t| crate::alias::fixed_vector(t).is_some()) {
                // 都是同宽的整向量读写（道数 / 道宽不同）：分区取第一个向量类型，别的经向量间 bitcast
                Some(tys[0].clone())
            } else if tys.iter().any(|t| crate::alias::fixed_vector(t).is_some()) {
                // 向量与标量混着读写：8 字节、向量都是道宽至少 8 位的 64 位短向量时分区取 i64，向量经 bitcast（aarch64 选指令
                // `fmov x, d` / `fmov d, x`；x86 / riscv 本来就选不出 64 位短向量，不会碰到）——xxh3 scramble 的 vmovn：
                // store vector<2xi32> 紧接着 load i64，四对共用一个 8 字节槽，原来提升不了，留到机器码成 stur / ldur 同槽，
                // 摆放不同时在 0.35 与 1.3 两档间跳（同 LLVM SROA 插 bitcast）。更宽的（如 i128 与 128 位向量）：x86 选指令没有
                // i128 ⇄ 向量的 bitcast，不定类型（同 21c15b8d3 之前）
                let short = |t: &&Type<'_>| match crate::alias::fixed_vector(t) {
                    Some((n, e)) => {
                        let w = match e {
                            Type::Integer { width, .. } => *width,
                            Type::Float(k) => k.bits(),
                            _ => return false,
                        };
                        w >= 8 && u64::from(w) * n == 64
                    }
                    None => true,
                };
                (len == 8 && tys.iter().all(short)).then(|| Type::int(64))
            } else if self.sroaptr
                && let Some(pt) = tys.iter().find(|t| matches!(kind::<P>(t), Some(Kind::Ptr)))
                && tys.iter().all(|t| matches!(kind::<P>(t), Some(Kind::Ptr)) || matches!(kind::<P>(t), Some(Kind::Int(w)) if u64::from(w) == len * 8))
            {
                // 试验开关 MLIRUNO_EXP_SROAPTR：指针与同宽整数混着读写（枚举两个变体共用一个槽：RustcEntry 的 Occupied 放
                // &mut RawTable、Vacant 放 hash）时分区定成指针，整数读写那边经 inttoptr / ptrtoint（convert）。原来定成整数，
                // 放指针的那条路要 ptrtoint 栈上 HashMap 的地址，逃逸分析一律当捕获，读出来的指针（ctrl 数组）就证不出指不到
                // 这个 HashMap，kern::map 主环每圈重读 ctrl / bucket_mask（同 LLVM：它的 SROA 在这种情形下也保留指针）
                Some((*pt).clone())
            } else if len <= 16 {
                Some(Type::int(len as u32 * 8))
            } else {
                // 更宽的整数分区段内插入 / 取出的掩码算不了（也没有那么宽的选指令），不定类型
                None
            };
        }
        Some(parts)
    }

    /// 拆 `alloca`；动了 IR 为真
    fn split(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, alloca: OpId) -> bool {
        let Some(a) = ssa.op(alloca).get::<llvm::AllocaOp>() else { return false };
        if a.inalloca {
            return false;
        }
        let Attribute::Type(elem) = &a.elem_type else { return false };
        let (Some(n), Some((esize, ealign))) = (ssa.const_int(a.array_size), crate::alias::size_align(&LlvmLayout::<P>::new(), elem)) else { return false };
        let Some(size) = n.as_i64().and_then(|n| u64::try_from(n).ok()).and_then(|n| n.checked_mul(esize)) else { return false };
        if size == 0 || size > MAX_BYTES {
            return false;
        }
        let slot = ssa.op(alloca).result(0);
        let Some((accs, geps, marks)) = self.collect(ssa, slot, size) else { return false };
        let calls: Vec<OpId> = accs.iter().filter_map(|a| if let Access::Call { op } = a { Some(*op) } else { None }).collect();
        if !calls.is_empty() && !worth_call_split(ssa, &accs, &calls) {
            return false;
        }
        let Some(mut parts) = self.partition(&accs, size) else { return false };
        // 每个调用前后各写回 / 读回全部分区：分区 × 调用多了（json 的解析器结构，十几个字段、十几个调用）得不偿失
        if parts.len() * calls.len() > MAX_CALL_COPIES {
            return false;
        }
        // 拆了也不会更好：只有一个占满的分区，且没有类型可用，或槽本来就是这个类型、只被直接读写
        if let [p] = &parts[..]
            && p.start == 0
            && p.end == size
        {
            let direct = geps.is_empty() && accs.iter().all(|x| matches!(x, Access::Load { ty, .. } | Access::Store { ty, .. } if Some(ty) == p.ty.as_ref()));
            if p.ty.is_none() || (direct && n.is_one() && Some(elem) == p.ty.as_ref()) {
                return false;
            }
        }

        let orig_align = align_of(&a.alignment).unwrap_or(ealign);
        let ptr_ty = ssa.value(slot).ty_id();
        let mut b = Build::new(ssa, cx.dialects());
        let here = At::Before(alloca);
        let h_res = mlircontext::Ty::I64;
        let one = b.value(&llvm::ConstantOp { value: Attribute::of_int(1, Type::int(64)), res: h_res, ..Default::default() }, here);
        for p in &mut parts {
            let len = p.end - p.start;
            let t = p.ty.clone().unwrap_or_else(|| mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{len} x i8>")));
            p.align = orig_align.min(low_bit(p.start));
            p.ptr = Some(b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(t), alignment: align_attr(p.align), res: ptr_ty, ..Default::default() }, here));
        }

        for acc in &accs {
            match acc {
                Access::Load { op, off, ty } => {
                    let p = parts.iter().find(|p| p.start <= *off && *off < p.end).expect("读落在某个分区里");
                    let at = At::Before(*op);
                    let old = b.ssa.op(*op).get::<llvm::LoadOp>().expect("读");
                    if let Some(pt) = &p.ty {
                        let h_res = b.ssa.interners().legacy_ty(&pt);
                        let v = b.value(&llvm::LoadOp { addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), res: h_res, ..Default::default() }, at);
                        let n = type_size::<P>(ty).expect("收集时算过");
                        let v = if (*off, off + n) == (p.start, p.end) { convert::<P>(&mut b, v, pt, ty, at) } else { extract(&mut b, v, p, *off - p.start, n, at) };
                        b.ssa.op_mut(*op).replace(&[v]);
                    } else {
                        let (addr, al) = inside(&mut b, p, *off, at);
                        let al = align_of(&old.alignment).map_or(al, |x| x.min(al));
                        let new = llvm::LoadOp { addr, alignment: align_attr(al), ..old };
                        b.ssa.op_mut(*op).update(&new).expect("同一个 op");
                    }
                }
                Access::Store { op, off, ty } => {
                    let p = parts.iter().find(|p| p.start <= *off && *off < p.end).expect("写落在某个分区里");
                    let at = At::Before(*op);
                    let old = b.ssa.op(*op).get::<llvm::StoreOp>().expect("写");
                    if let Some(pt) = &p.ty {
                        let n = type_size::<P>(ty).expect("收集时算过");
                        if (*off, off + n) == (p.start, p.end) {
                            let v = convert::<P>(&mut b, old.value, ty, pt, at);
                            b.op(&llvm::StoreOp { value: v, addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), ..Default::default() }, at);
                        } else {
                            insert(&mut b, old.value, p, *off - p.start, n, at);
                        }
                        b.ssa.op_mut(*op).erase();
                    } else {
                        let (addr, al) = inside(&mut b, p, *off, at);
                        let al = align_of(&old.alignment).map_or(al, |x| x.min(al));
                        let new = llvm::StoreOp { addr, alignment: align_attr(al), ..old };
                        b.ssa.op_mut(*op).update(&new).expect("同一个 op");
                    }
                }
                Access::Copy { op, off, len, dst, other } => {
                    let at = At::Before(*op);
                    for p in parts.iter().filter(|p| p.start < off + len && *off < p.end) {
                        let (s, e) = (p.start.max(*off), p.end.min(off + len));
                        let q = offset(&mut b, *other, s - off, at);
                        match &p.ty {
                            Some(pt) if (s, e) == (p.start, p.end) => {
                                let ptr = p.ptr.expect("新槽");
                                let (from, to, fa, ta) = if *dst { (q, ptr, 1, p.align) } else { (ptr, q, p.align, 1) };
                                let h_res = b.ssa.interners().legacy_ty(&pt);
                                let v = b.value(&llvm::LoadOp { addr: from, alignment: align_attr(fa), res: h_res, ..Default::default() }, at);
                                b.op(&llvm::StoreOp { value: v, addr: to, alignment: align_attr(ta), ..Default::default() }, at);
                            }
                            // 加宽的整数分区只复制一部分：按 1 / 2 / 4 字节的块逐块读出移位、或写进去
                            Some(pt) if matches!(kind::<P>(pt), Some(Kind::Int(_))) => {
                                let mut c = s;
                                while c < e {
                                    let k = [4u64, 2, 1].into_iter().find(|&k| c + k <= e && (c - p.start) % k == 0).unwrap_or(1);
                                    let qc = offset(&mut b, *other, c - off, at);
                                    if *dst {
                                        let h_res = b.ssa.interners().legacy_ty(&Type::int(k as u32 * 8));
                                        let x = b.value(&llvm::LoadOp { addr: qc, alignment: align_attr(1), res: h_res, ..Default::default() }, at);
                                        insert(&mut b, x, p, c - p.start, k, at);
                                    } else {
                                        let h_res = b.ssa.interners().legacy_ty(&pt);
                                        let whole = b.value(&llvm::LoadOp { addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), res: h_res, ..Default::default() }, at);
                                        let x = extract(&mut b, whole, p, c - p.start, k, at);
                                        b.op(&llvm::StoreOp { value: x, addr: qc, alignment: align_attr(1), ..Default::default() }, at);
                                    }
                                    c += k;
                                }
                            }
                            _ => {
                                let (ours, _) = inside(&mut b, p, s, at);
                                let n = int64(&mut b, (e - s) as i64, at);
                                let (d, sr) = if *dst { (ours, q) } else { (q, ours) };
                                b.op(&llvm::MemcpyOp { dst: d, src: sr, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
                            }
                        }
                    }
                    b.ssa.op_mut(*op).erase();
                }
                Access::Dyn { op, off, .. } => {
                    let p = parts.iter().find(|p| p.start <= *off && *off < p.end).expect("动态下标落在某个分区里");
                    let at = At::Before(*op);
                    let (addr, _) = inside(&mut b, p, *off, at);
                    let old = b.ssa.op(*op).get::<llvm::GEPOp>().expect("gep");
                    let new = llvm::GEPOp { base: addr, ..old };
                    b.ssa.op_mut(*op).update(&new).expect("同一个 op");
                }
                Access::Call { op } => {
                    // 调用前把各分区写回原槽、调用后读回（原槽在调用之外没人碰）。调用后的那些插在调用的下一条 op 之前：原来每条都
                    // At::After(调用)，后建的排到先建的前面，读回的序列整个倒过来（先写新槽、再读原槽、最后才算原槽地址），用在定义
                    // 之前（第六十一轮 json Value::deserialize：SROA 预拆分让这个经调用逃逸的槽第一次拆得开，x86 调度因此成环卡死）
                    let after = b.ssa.op(*op).next().map_or(At::After(*op), At::Before);
                    for p in &parts {
                        let ptr = p.ptr.expect("新槽");
                        let len = p.end - p.start;
                        for (before, at) in [(true, At::Before(*op)), (false, after)] {
                            let q = offset(&mut b, slot, p.start, at);
                            let qa = orig_align.min(low_bit(p.start));
                            let (from, to, fa, ta) = if before { (ptr, q, p.align, qa) } else { (q, ptr, qa, p.align) };
                            match &p.ty {
                                Some(pt) => {
                                    let h_res = b.ssa.interners().legacy_ty(&pt);
                                    let v = b.value(&llvm::LoadOp { addr: from, alignment: align_attr(fa), res: h_res, ..Default::default() }, at);
                                    b.op(&llvm::StoreOp { value: v, addr: to, alignment: align_attr(ta), ..Default::default() }, at);
                                }
                                None => {
                                    let n = int64(&mut b, len as i64, at);
                                    b.op(&llvm::MemcpyOp { dst: to, src: from, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
                                }
                            }
                        }
                    }
                }
                Access::Set { op, off, len, val } => {
                    let at = At::Before(*op);
                    for p in parts.iter().filter(|p| p.start < off + len && *off < p.end) {
                        let (s, e) = (p.start.max(*off), p.end.min(off + len));
                        let whole = (s, e) == (p.start, p.end);
                        let filled = match (&p.ty, val) {
                            (Some(pt), Fill::Const(c)) if whole => splat::<P>(&mut b, pt, *c, at),
                            _ => None,
                        };
                        if let Some(v) = filled {
                            b.op(&llvm::StoreOp { value: v, addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), ..Default::default() }, at);
                            continue;
                        }
                        let (ours, _) = inside(&mut b, p, s, at);
                        let n = int64(&mut b, (e - s) as i64, at);
                        let byte = match val {
                            Fill::Const(c) => b.value(&llvm::ConstantOp { value: Attribute::of_int((*c as i8) as i128, Type::int(8)), res: mlircontext::Ty::I8, ..Default::default() }, at),
                            Fill::Value(x) => *x,
                        };
                        b.op(&llvm::MemsetOp { dst: ours, val: byte, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
                    }
                    b.ssa.op_mut(*op).erase();
                }
            }
        }
        for &m in &marks {
            b.ssa.op_mut(m).erase();
        }
        for &g in geps.iter().rev() {
            b.ssa.op_mut(g).erase();
        }
        if !calls.is_empty() {
            // 原槽留给调用
            return true;
        }
        let size_def = b.ssa.op(alloca).get::<llvm::AllocaOp>().map(|x| x.array_size);
        b.ssa.op_mut(alloca).erase();
        if let Some(c) = size_def.and_then(|v| (!b.ssa.value(v).has_uses()).then(|| b.ssa.value(v).defining_op()).flatten()) {
            b.ssa.op_mut(c).erase();
        }
        true
    }
}

/// `w` 位整数常量（按无符号的位给）
/// `w` 位（≤ 128）整数常量，值按 `w` 位截断后按有符号写出
fn iconst(b: &mut Build<'_, '_>, w: u32, v: u128, at: At) -> ValueId {
    let x = if w < 128 { ((v << (128 - w)) as i128) >> (128 - w) } else { v as i128 };
    b.value(&llvm::ConstantOp { value: Attribute::of_int(x as i128, Type::int(w)), res: b.ssa.interners().legacy_ty(&Type::int(w)), ..Default::default() }, at)
}

/// 加宽的整数分区值 `v` 里第 `at_byte` 字节起的 `n` 字节（小端：右移再截断）
fn extract(b: &mut Build<'_, '_>, v: ValueId, p: &Part, at_byte: u64, n: u64, at: At) -> ValueId {
    if let Some((lane, ety)) = vector_lane(p, at_byte, n) {
        let k = int64(b, lane, at);
        return b.value(&llvm::ExtractElementOp { vector: v, position: k, res: b.ssa.interners().legacy_ty(&ety), ..Default::default() }, at);
    }
    let w = ((p.end - p.start) * 8) as u32;
    let v = if at_byte == 0 { v } else {
        let sh = iconst(b, w, u128::from(at_byte * 8), at);
        b.value(&llvm::LShrOp { lhs: v, rhs: sh, res: b.ssa.interners().legacy_ty(&Type::int(w)), ..Default::default() }, at)
    };
    if n * 8 == u64::from(w) { v } else { b.value(&llvm::TruncOp { arg: v, res: b.ssa.interners().legacy_ty(&Type::int(n as u32 * 8)), ..Default::default() }, at) }
}

/// 把 `n` 字节的整数 `x` 写进加宽的整数分区第 `at_byte` 字节起：读整块、清掉这几个字节、或进移好位的 `x`、写回
fn insert(b: &mut Build<'_, '_>, x: ValueId, p: &Part, at_byte: u64, n: u64, at: At) {
    if let Some((lane, _)) = vector_lane(p, at_byte, n) {
        let vt = p.ty.clone().expect("向量分区");
        let ptr = p.ptr.expect("新槽");
        let h_res = b.ssa.interners().legacy_ty(&vt);
        let cur = b.value(&llvm::LoadOp { addr: ptr, alignment: align_attr(p.align), res: h_res, ..Default::default() }, at);
        let k = int64(b, lane, at);
        let h_res = b.ssa.interners().legacy_ty(&vt);
        let v = b.value(&llvm::InsertElementOp { vector: cur, value: x, position: k, res: h_res, ..Default::default() }, at);
        b.op(&llvm::StoreOp { value: v, addr: ptr, alignment: align_attr(p.align), ..Default::default() }, at);
        return;
    }
    let w = ((p.end - p.start) * 8) as u32;
    let wt = Type::int(w);
    let ptr = p.ptr.expect("新槽");
    let h_res = b.ssa.interners().legacy_ty(&wt);
    let cur = b.value(&llvm::LoadOp { addr: ptr, alignment: align_attr(p.align), res: h_res, ..Default::default() }, at);
    // 掩码按 u128 算：分区可以是 i128（原来按 u64 算，w = 128 时 `1 << w` 溢出成 0，keep 成了 0，写一段就把整个分区清掉——
    // b64 的 Result 载荷按段拷进 i128 分区后其余字节全丢）
    let all = |bits: u64| if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 };
    let field = all(n * 8) << (at_byte * 8);
    let keep = iconst(b, w, !field & all(u64::from(w)), at);
    let h_res = b.ssa.interners().legacy_ty(&wt);
    let cur = b.value(&llvm::AndOp { lhs: cur, rhs: keep, res: h_res, ..Default::default() }, at);
    let h_res = b.ssa.interners().legacy_ty(&wt);
    let x = b.value(&llvm::ZExtOp { arg: x, res: h_res, ..Default::default() }, at);
    let x = if at_byte == 0 { x } else {
        let sh = iconst(b, w, u128::from(at_byte * 8), at);
        b.value(&llvm::ShlOp { lhs: x, rhs: sh, res: b.ssa.interners().legacy_ty(&wt), ..Default::default() }, at)
    };
    let h_res = b.ssa.interners().legacy_ty(&wt);
    let v = b.value(&llvm::OrOp { lhs: cur, rhs: x, res: h_res, ..Default::default() }, at);
    b.op(&llvm::StoreOp { value: v, addr: ptr, alignment: align_attr(p.align), ..Default::default() }, at);
}

/// 向量分区里按道对齐的 `n` 字节读写（道宽恰好 `n`）：（第几道，道类型）
fn vector_lane(p: &Part, at_byte: u64, n: u64) -> Option<(i64, Type<'static>)> {
    let vt = p.ty.as_ref()?;
    let (lanes, ety) = crate::alias::fixed_vector(vt)?;
    let len = p.end - p.start;
    let lane_bytes = len / lanes;
    (lane_bytes == n && at_byte % n == 0 && lanes * n == len).then(|| (i64::try_from(at_byte / n).unwrap_or(0), mlircontext::IntoStatic::into_static(ety.clone())))
}

/// 分区 `p` 里的读写要么是同一个整向量类型 `<N x T>`（`tys` 里的向量都是它），要么是按道对齐、类型恰为 `T` 的标量：给出这个向量类型
fn lane_vector<P: PtrWidth>(accs: &[Access], p: &Part, tys: &[&Type<'static>]) -> Option<Type<'static>> {
    let v = tys.iter().find(|t| crate::alias::fixed_vector(t).is_some())?;
    let (lanes, ety) = crate::alias::fixed_vector(v)?;
    let len = p.end - p.start;
    if type_size::<P>(v)? != len || len % lanes != 0 {
        return None;
    }
    let n = len / lanes;
    for a in accs {
        // 复制 / 填充只许整个分区（部分复制的拆法只认整数分区）
        if let Access::Copy { off, len: l, .. } | Access::Set { off, len: l, .. } = a {
            if *off < p.end && p.start < off + l && (*off > p.start || off + l < p.end) {
                return None;
            }
            continue;
        }
        let (Access::Load { off, ty, .. } | Access::Store { off, ty, .. }) = a else { continue };
        let sz = type_size::<P>(ty)?;
        if *off >= p.end || off + sz <= p.start {
            continue;
        }
        let whole = *off == p.start && ty == *v;
        let lane = *ty == *ety && sz == n && (off - p.start) % n == 0 && *off >= p.start && off + sz <= p.end;
        if !whole && !lane {
            return None;
        }
    }
    Some((*v).clone())
}

/// 经调用逃逸的槽拆开时，分区数 × 调用数的上限（Vec 的 ptr / cap / len 三个分区、一两个调用）
const MAX_CALL_COPIES: usize = 6;

/// 经调用逃逸的槽值不值得拆（[`Access::Call`]）：槽在某个循环里的块中被直接读写、那个块里又没有这种调用——
/// 只经调用访问的槽（迭代器每圈传给 next）拆了每次调用前后白白多一遍写回 / 读回；拆过一次留下的原槽，读写都紧挨着调用，不会再拆
fn worth_call_split(ssa: &SsaCfg<'_>, accs: &[Access], calls: &[OpId]) -> bool {
    let call_blocks: Vec<_> = calls.iter().filter_map(|&c| ssa.op(c).parent_block()).collect();
    accs.iter().any(|a| {
        if !matches!(a, Access::Load { .. } | Access::Store { .. }) {
            return false;
        }
        let Some(b) = ssa.op(a.op()).parent_block() else { return false };
        !call_blocks.contains(&b) && in_cycle(ssa, b)
    })
}

/// 块 `b` 在某个环上（从它的后继走得回它，至多看 256 块）
fn in_cycle(ssa: &SsaCfg<'_>, b: mlircontext::BlockId) -> bool {
    let mut seen = Vec::new();
    let mut work: Vec<mlircontext::BlockId> = ssa.block(b).last_op().map_or_else(Vec::new, |t| ssa.op(t).successors().to_vec());
    while let Some(x) = work.pop() {
        if x == b {
            return true;
        }
        if seen.contains(&x) || seen.len() > 256 {
            continue;
        }
        seen.push(x);
        if let Some(t) = ssa.block(x).last_op() {
            work.extend(ssa.op(t).successors().iter().copied());
        }
    }
    false
}

/// `i64` 常量
fn int64(b: &mut Build<'_, '_>, v: i64, at: At) -> ValueId {
    b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, Type::int(64)), res: mlircontext::Ty::I64, ..Default::default() }, at)
}

/// 指针 `p` 加 `d` 字节
fn offset(b: &mut Build<'_, '_>, p: ValueId, d: u64, at: At) -> ValueId {
    if d == 0 {
        return p;
    }
    let res = b.ssa.interners().legacy_ty(&b.ty(p));
    b.value(
        &llvm::GEPOp {
            base: p,
            raw_constant_indices: Attribute::dense_array(32, &[d]),
            elem_type: Attribute::Type(Type::int(8)),
            res,
            ..Default::default()
        },
        at,
    )
}

/// 分区 `p` 里原偏移 `off` 处的地址与它的对齐
fn inside(b: &mut Build<'_, '_>, p: &Part, off: u64, at: At) -> (ValueId, u64) {
    let d = off - p.start;
    (offset(b, p.ptr.expect("新槽"), d, at), p.align.min(low_bit(d)))
}

/// 同宽标量之间的转换（整数 / 浮点 / 指针）
fn convert<P: PtrWidth>(b: &mut Build<'_, '_>, v: ValueId, from: &Type<'static>, to: &Type<'static>, at: At) -> ValueId {
    if from == to {
        return v;
    }
    let (Some(kf), Some(kt)) = (kind::<P>(from), kind::<P>(to)) else { return v };
    let size = type_size::<P>(from).unwrap_or(0);
    let int = Type::int(size as u32 * 8);
    match (kf, kt) {
        (Kind::Ptr, Kind::Int(_)) => b.value(&llvm::PtrToIntOp { arg: v, res: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at),
        (Kind::Int(_), Kind::Ptr) => b.value(&llvm::IntToPtrOp { arg: v, res: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at),
        (Kind::Ptr, Kind::Float | Kind::Vec) => {
            let h_res = b.ssa.interners().legacy_ty(&int);
            let i = b.value(&llvm::PtrToIntOp { arg: v, res: h_res, ..Default::default() }, at);
            b.value(&llvm::BitcastOp { arg: i, res: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at)
        }
        (Kind::Float | Kind::Vec, Kind::Ptr) => {
            let h_res = b.ssa.interners().legacy_ty(&int);
            let i = b.value(&llvm::BitcastOp { arg: v, res: h_res, ..Default::default() }, at);
            b.value(&llvm::IntToPtrOp { arg: i, res: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at)
        }
        _ => b.value(&llvm::BitcastOp { arg: v, res: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at),
    }
}

/// 全是字节 `c` 的 `t` 型常量；做不出（非零的指针等）为 `None`
fn splat<P: PtrWidth>(b: &mut Build<'_, '_>, t: &Type<'static>, c: u8, at: At) -> Option<ValueId> {
    let size = type_size::<P>(t)?;
    match kind::<P>(t)? {
        Kind::Ptr | Kind::Vec => (c == 0).then(|| b.value(&llvm::ZeroOp { res: b.ssa.interners().legacy_ty(&t), ..Default::default() }, at)),
        k => {
            if size > 8 && c != 0 && c != 0xff {
                return None;
            }
            let w = size as u32 * 8;
            let x: i64 = if c == 0 {
                0
            } else if c == 0xff {
                -1
            } else {
                let mut x: u64 = 0;
                for _ in 0..size {
                    x = (x << 8) | u64::from(c);
                }
                if w < 64 { ((x << (64 - w)) as i64) >> (64 - w) } else { x as i64 }
            };
            let int = Type::int(w);
            let h_res = b.ssa.interners().legacy_ty(&int);
            let v = b.value(&llvm::ConstantOp { value: Attribute::of_int(i128::from(x), int.clone()), res: h_res, ..Default::default() }, at);
            Some(if matches!(k, Kind::Int(_)) { v } else { b.value(&llvm::BitcastOp { arg: v, res: b.ssa.interners().legacy_ty(&t), ..Default::default() }, at) })
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{Mem2Reg, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new()
            .add(ScalarReplacementOfAggregates::<crate::alias::P64>::new())
            .add(Mem2Reg::new())
            .run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec())
            .unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 同 [`run`]，SROA 用给定的开关
    fn run_with(src: &str, pass: ScalarReplacementOfAggregates<crate::alias::P64>) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(pass).add(Mem2Reg::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    fn sroaptr() -> ScalarReplacementOfAggregates<crate::alias::P64> {
        ScalarReplacementOfAggregates { sroaptr: true, ..ScalarReplacementOfAggregates::new() }
    }

    /// SROAPTR：枚举两个变体共用一个 8 字节槽，一条路放指针、一条路放 i64（RustcEntry 的 Occupied / Vacant）。关着时分区定成
    /// i64、放指针那条路 ptrtoint 指针本身（逃逸分析当捕获）；开着时分区定成指针，整数那条路 inttoptr，指针不再被转成整数。两种都提升
    #[test]
    fn ptr_and_int_share_slot() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %h: i64, %c: i1) -> i64 {
  %n = llvm.mlir.constant(8 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %p, %a : !llvm.ptr, !llvm.ptr
  llvm.br ^bb3
^bb2:
  llvm.store %h, %a : i64, !llvm.ptr
  llvm.br ^bb3
^bb3:
  %x = llvm.load %a : !llvm.ptr -> i64
  llvm.return %x : i64
}
"#;
        let off = run(src);
        assert!(!off.contains("llvm.alloca") && off.contains("llvm.ptrtoint %arg0"), "{off}");
        let on = run_with(src, sroaptr());
        assert!(!on.contains("llvm.alloca") && !on.contains("llvm.ptrtoint %arg0") && on.contains("llvm.inttoptr"), "{on}");
    }

    /// SROAPTR 开着时短向量与 i64 混着的槽照旧定成 i64、向量经 bitcast（不受指针那条规则影响），指针与短向量混着的槽也照旧提升
    #[test]
    fn sroaptr_keeps_vector_mixes() {
        let vec_i64 = r#"llvm.func @f(%v: vector<2xi32>) -> i64 {
  %n = llvm.mlir.constant(8 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.store %v, %a : vector<2xi32>, !llvm.ptr
  %x = llvm.load %a : !llvm.ptr -> i64
  llvm.return %x : i64
}
"#;
        let got = run_with(vec_i64, sroaptr());
        assert!(got.contains("llvm.bitcast") && !got.contains("llvm.alloca"), "{got}");
        let ptr_vec = r#"llvm.func @f(%p: !llvm.ptr, %v: vector<2xi32>, %c: i1) -> vector<2xi32> {
  %n = llvm.mlir.constant(8 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %p, %a : !llvm.ptr, !llvm.ptr
  llvm.br ^bb3
^bb2:
  llvm.store %v, %a : vector<2xi32>, !llvm.ptr
  llvm.br ^bb3
^bb3:
  %x = llvm.load %a : !llvm.ptr -> vector<2xi32>
  llvm.return %x : vector<2xi32>
}
"#;
        for got in [run(ptr_vec), run_with(ptr_vec, sroaptr())] {
            assert!(!got.contains("llvm.alloca"), "{got}");
        }
    }

    /// lifetime 标记不挡拆分：能拆的槽连标记一起拆掉、提升；地址被调用拿走、拆不动的槽保留标记给栈着色
    #[test]
    fn lifetime_marks() {
        let src = r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%x: i64) -> i64 {
  %one = llvm.mlir.constant(1 : i64) : i64
  %p = llvm.alloca %one x i64 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %q = llvm.alloca %one x !llvm.array<4 x i64> {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.intr.lifetime.start %p : !llvm.ptr
  llvm.intr.lifetime.start %q : !llvm.ptr
  llvm.store %x, %p : i64, !llvm.ptr
  %v = llvm.load %p : !llvm.ptr -> i64
  llvm.call @g(%q) : (!llvm.ptr) -> ()
  llvm.intr.lifetime.end %q : !llvm.ptr
  llvm.intr.lifetime.end %p : !llvm.ptr
  llvm.return %v : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.alloca").count(), 1, "{got}");
        assert_eq!(got.matches("llvm.intr.lifetime").count(), 2, "{got}");
    }

    /// b64：i128 分区里按段插入（复制进 4 字节）——保留其余位的掩码要按 128 位算（原来按 u64 算成 0，整个分区被清掉）
    #[test]
    fn insert_into_i128_partition_keeps_other_bits() {
        let src = r#"llvm.func @f(%x: i128, %q: !llvm.ptr) -> i128 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %four = llvm.mlir.constant(4 : i64) : i64
  %p = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.store %x, %p : i128, !llvm.ptr
  "llvm.intr.memcpy"(%p, %q, %four) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  %y = llvm.load %p : !llvm.ptr -> i128
  llvm.return %y : i128
}
"#;
        let got = run(src);
        assert!(got.contains("-4294967296 : i128"), "保留高 96 位的掩码：{got}");
    }

    /// 预拆分的后备（presplit_pieces）：i128 读被两个写用、写在不同块里（不能换成一次整段复制），源槽按 8 字节写过：
    /// 读与两个写都拆成 i64 段，源槽、目的槽都能提升，不剩 i128 读写
    #[test]
    fn presplit_pieces_multi_store() {
        let src = r#"llvm.func @f(%a: !llvm.ptr, %b: i64, %c: i1) -> i64 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %p = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %q = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %r = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.store %a, %p {alignment = 8 : i64} : !llvm.ptr, !llvm.ptr
  %p8 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %b, %p8 {alignment = 8 : i64} : i64, !llvm.ptr
  %w = llvm.load %p {alignment = 1 : i64} : !llvm.ptr -> i128
  llvm.store %w, %q {alignment = 1 : i64} : i128, !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %w, %r {alignment = 1 : i64} : i128, !llvm.ptr
  %r8 = llvm.getelementptr %r[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %y = llvm.load %r8 {alignment = 8 : i64} : !llvm.ptr -> i64
  llvm.return %y : i64
^bb2:
  %z = llvm.load %q {alignment = 8 : i64} : !llvm.ptr -> i64
  llvm.return %z : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("i128"), "i128 读写都拆成 i64 段：{got}");
    }

    /// 经 nocapture 调用逃逸的槽拆开时，调用后的读回按建的次序排（原地址的 gep、读原槽、写新槽），不倒过来：原来每条都插在
    /// At::After(调用)，后建的排到前面，读回整段倒序、用在定义之前（第六十一轮 json Value::deserialize，x86 调度成环卡死）
    #[test]
    fn call_reload_keeps_order() {
        let src = r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%a: i64, %b: i64, %q: !llvm.ptr) {
  %n = llvm.mlir.constant(16 : i64) : i64
  %s = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.store %a, %s {alignment = 8 : i64} : i64, !llvm.ptr
  %s8 = llvm.getelementptr %s[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %b, %s8 {alignment = 8 : i64} : i64, !llvm.ptr
  llvm.call @g(%s) : (!llvm.ptr {llvm.nocapture}) -> ()
  %w = llvm.load %s {alignment = 8 : i64} : !llvm.ptr -> i128
  llvm.store %w, %q {alignment = 1 : i64} : i128, !llvm.ptr
  llvm.return
}
"#;
        let got = run(src);
        // 调用之后，每个值都在用到它之前定义
        let after: Vec<&str> = got.lines().skip_while(|l| !l.contains("llvm.call @g")).skip(1).collect();
        let mut defined: Vec<String> = Vec::new();
        for l in &after {
            let used: Vec<&str> = l.split(|c: char| !(c.is_alphanumeric() || c == '%' || c == '_')).filter(|t| t.starts_with('%')).collect();
            let def = l.split('=').next().filter(|_| l.contains(" = ")).map(|x| x.trim().to_string());
            for u in used.iter().skip(if def.is_some() { 1 } else { 0 }) {
                let produced_later = after.iter().skip_while(|x| *x != l).skip(1).any(|x| x.trim_start().starts_with(&alloc::format!("{u} ")));
                assert!(!produced_later, "{u} 在用到之后才定义：{got}");
            }
            if let Some(d) = def {
                defined.push(d);
            }
        }
        assert!(!got.contains("i128"), "i128 读写拆成 i64 段：{got}");
    }

    /// xxh3 的 acc：整向量读写之外按 u64 读一道——分区取 vector<2xi64>，标量读成 extractelement，槽整个提升（不剩 alloca）
    #[test]
    fn vector_partition_with_lane_reads() {
        let src = r#"llvm.func @f(%x: vector<2xi64>) -> i64 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 16 : i64} : (i64) -> !llvm.ptr
  llvm.store %x, %a : vector<2xi64>, !llvm.ptr
  %v = llvm.load %a : !llvm.ptr -> vector<2xi64>
  %w = llvm.add %v, %x : vector<2xi64>
  llvm.store %w, %a : vector<2xi64>, !llvm.ptr
  %h = llvm.getelementptr %a[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %r = llvm.load %h : !llvm.ptr -> i64
  llvm.return %r : i64
}
"#;
        let got = run(src);
        // 整个提升：没有 alloca，按 u64 读的那道成 extractelement（偏移 8 = 第 1 道）
        assert!(got.contains("llvm.extractelement") && !got.contains("llvm.alloca") && got.contains("vector<2xi64>"), "{got}");
    }

    /// stride_load 的数组 IntoIter：start@0、end@8 按常量偏移读写，data 经 `inbounds nuw` 的动态下标读——start / end 拆出去，
    /// data 整段留在新的字节数组槽里；动态下标不是 nuw 时整个槽不拆
    #[test]
    fn dyn_index_tail_stays_in_memory() {
        let src = |flags: &str| alloc::format!(r#"llvm.func @f(%i: i64) -> i64 {{
  %n = llvm.mlir.constant(48 : i64) : i64
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  %a = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  llvm.store %c0, %a : i64, !llvm.ptr
  %e = llvm.getelementptr %a[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %c4, %e : i64, !llvm.ptr
  %d = llvm.getelementptr %a[16] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %c7, %d : i64, !llvm.ptr
  %s = llvm.load %a : !llvm.ptr -> i64
  %x = llvm.getelementptr {flags}%d[%s] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<8 x i8>
  %v = llvm.load %x : !llvm.ptr -> i64
  %end = llvm.load %e : !llvm.ptr -> i64
  %r = llvm.add %v, %end : i64
  llvm.return %r : i64
}}
"#);
        let got = run(&src("inbounds|nuw "));
        assert!(got.contains("!llvm.array<32 x i8>"), "data 留成 32 字节的槽：{got}");
        let got = run(&src(""));
        assert!(got.contains("alloca %") && !got.contains("!llvm.array<32 x i8>"), "没有 nuw 不拆：{got}");
    }

    /// hex 的 try_fold：Result 临时量整块读出、lifetime.start 目的槽、写进目的槽（两边都有按字段的读写）——复制放在写处，预拆分照做，
    /// 两个槽都能按字段拆开（8895a58b2 一律放读处时被目的槽的 lifetime.start 挡住）
    #[test]
    fn presplit_after_dst_lifetime_start() {
        let src = r#"llvm.func @f(%t: i32, %v: i8) -> i8 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %b = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %a4 = llvm.getelementptr %a[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %t, %a : i32, !llvm.ptr
  llvm.store %v, %a4 : i8, !llvm.ptr
  %x = llvm.load %a : !llvm.ptr -> i128
  llvm.intr.lifetime.start %b : !llvm.ptr
  llvm.store %x, %b : i128, !llvm.ptr
  %b4 = llvm.getelementptr %b[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %y = llvm.load %b4 : !llvm.ptr -> i8
  llvm.return %y : i8
}
"#;
        let got = run(src);
        assert!(!got.contains("i128"), "{got}");
    }

    /// b64：整块读与写之间夹着源槽的 lifetime.end——预拆分的复制放在读处，拆出的读仍在 lifetime.end 之前
    /// 槽里的 Result（标签 i8、错误字节 i8、偏移 i64）整个读成 i128 复制到 sret 的 `%out[8]`，中间隔着槽的
    /// lifetime.end、目的地址在读之后才算（b64 decode）：gep 挪到读前、复制放在读处，槽按切片拆开，标签提升成 SSA
    #[test]
    fn presplit_moves_late_dest_gep() {
        let src = r#"llvm.func @f(%out: !llvm.ptr, %c: i1, %v: i8, %o: i64) {
  %n = llvm.mlir.constant(16 : i64) : i64
  %t0 = llvm.mlir.constant(0 : i8) : i8
  %t1 = llvm.mlir.constant(1 : i8) : i8
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.intr.lifetime.start %a : !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %t1, %a : i8, !llvm.ptr
  %p1 = llvm.getelementptr %a[1] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %v, %p1 : i8, !llvm.ptr
  %p8 = llvm.getelementptr %a[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %o, %p8 : i64, !llvm.ptr
  llvm.br ^bb3
^bb2:
  llvm.store %t0, %a : i8, !llvm.ptr
  llvm.br ^bb3
^bb3:
  %tag = llvm.load %a : !llvm.ptr -> i8
  %e = llvm.icmp "eq" %tag, %t0 : i8
  llvm.cond_br %e, ^bb4, ^bb5
^bb4:
  llvm.intr.lifetime.end %a : !llvm.ptr
  llvm.return
^bb5:
  %x = llvm.load %a : !llvm.ptr -> i128
  llvm.intr.lifetime.end %a : !llvm.ptr
  %d = llvm.getelementptr %out[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %x, %d : i128, !llvm.ptr
  llvm.return
}
"#;
        let got = run(src);
        // 标签、错误字节、偏移都成了 SSA 值（只剩没人写过的 [2, 8) 空隙可能留一段复制）
        assert!(!got.contains("-> i128") && !got.contains("llvm.load"), "{got}");
    }

    #[test]
    fn presplit_not_across_lifetime_end() {
        let src = r#"llvm.func @g(!llvm.ptr)
llvm.func @f() -> i64 {
  %n = llvm.mlir.constant(24 : i64) : i64
  %m = llvm.mlir.constant(16 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %b = llvm.alloca %m x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.intr.lifetime.start %a : !llvm.ptr
  llvm.call @g(%a) : (!llvm.ptr) -> ()
  %p = llvm.getelementptr %a[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %x = llvm.load %p : !llvm.ptr -> i128
  llvm.intr.lifetime.end %a : !llvm.ptr
  llvm.store %x, %b : i128, !llvm.ptr
  %q = llvm.getelementptr %b[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %y = llvm.load %q : !llvm.ptr -> i64
  llvm.return %y : i64
}
"#;
        let got = run(src);
        // 读必须仍在 lifetime.end 之前
        let rd = got.find("llvm.load").expect("还有读");
        let end = got.find("llvm.intr.lifetime.end").unwrap_or(usize::MAX);
        assert!(rd < end, "{got}");
    }

    /// xxh3 accumulate_512_neon：NEON 值在两个 16 字节槽之间按 i128 拷贝、两边别处都按 vector<2xi64> 读写——拷贝改成向量类型后
    /// 两个槽都只剩向量读写，拆成有类型的槽（mem2reg 能提升），不出 i128 ⇄ 向量的 bitcast
    #[test]
    fn retype_i128_copy_to_vector() {
        let src = r#"llvm.func @f(%v: vector<2xi64>) -> vector<2xi64> {
  %n = llvm.mlir.constant(16 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 16 : i64} : (i64) -> !llvm.ptr
  %b = llvm.alloca %n x i8 {alignment = 16 : i64} : (i64) -> !llvm.ptr
  llvm.store %v, %a : vector<2xi64>, !llvm.ptr
  %x = llvm.load %a : !llvm.ptr -> i128
  llvm.store %x, %b : i128, !llvm.ptr
  %y = llvm.load %b : !llvm.ptr -> vector<2xi64>
  llvm.return %y : vector<2xi64>
}
"#;
        let got = run(src);
        assert!(!got.contains("i128") && !got.contains("llvm.bitcast"), "{got}");
    }

    /// xxh3 scramble 的 vmovn：8 字节槽上 store vector<2xi32> 紧接着 load i64——分区取 i64，向量写经 bitcast，槽只剩 i64 读写
    /// （mem2reg 能提升）；原来向量与标量混着时不定类型，槽一直留到机器码
    #[test]
    fn short_vector_and_i64_share_slot() {
        let src = r#"llvm.func @f(%v: vector<2xi32>) -> i64 {
  %n = llvm.mlir.constant(8 : i64) : i64
  %a = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  llvm.store %v, %a : vector<2xi32>, !llvm.ptr
  %x = llvm.load %a : !llvm.ptr -> i64
  llvm.return %x : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.bitcast") && !got.contains("vector<2xi32>, !llvm.ptr"), "{got}");
    }

    /// hex 的 GenericShunt::next：16 字节的 Option<Result<u8, FromHexError>> 临时量两条路按字段写（i32@0 / i8@4 / i64@8），
    /// 合流后按字段读，出错那条路把整块 i128 写进 *residual（不是 alloca）——预拆分成按分区的读写后槽能拆开、提升
    #[test]
    fn presplit_into_foreign_pointer() {
        let src = r#"llvm.func @f(%c: i1, %x: i32, %y: i8, %z: i64, %out: !llvm.ptr) -> i8 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %p = llvm.alloca %n x i8 {alignment = 8 : i64} : (i64) -> !llvm.ptr
  %p4 = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %p8 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %x, %p : i32, !llvm.ptr
  llvm.store %y, %p4 : i8, !llvm.ptr
  llvm.store %z, %p8 : i64, !llvm.ptr
  llvm.br ^bb3
^bb2:
  llvm.store %y, %p4 : i8, !llvm.ptr
  llvm.store %x, %p : i32, !llvm.ptr
  llvm.br ^bb3
^bb3:
  %t = llvm.load %p : !llvm.ptr -> i32
  %bad = llvm.icmp "eq" %t, %x : i32
  llvm.cond_br %bad, ^bb4, ^bb5
^bb4:
  %all = llvm.load %p : !llvm.ptr -> i128
  llvm.store %all, %out : i128, !llvm.ptr
  llvm.br ^bb5
^bb5:
  %v = llvm.load %p4 : !llvm.ptr -> i8
  llvm.return %v : i8
}
"#;
        let got = run(src);
        assert!(!got.contains("-> i128") && !got.contains("memmove"), "整块读应拆成按分区的读写：{got}");
    }

    /// hex 解码里 Result 的样子：同一个 4 字节槽一条路写 i32、另一条路只写低字节，合流后读低字节、再把后 3 字节复制走。
    /// 整数加宽后整个槽是一个 i32（窄读写移位 / 掩码，部分复制按 2 / 1 字节块），mem2reg 能提升
    #[test]
    fn widen_mixed_int_slot() {
        let src = r#"llvm.func @f(%c: i1, %x: i32, %y: i8, %out: !llvm.ptr) -> i8 {
  %one = llvm.mlir.constant(1 : i64) : i64
  %three = llvm.mlir.constant(3 : i64) : i64
  %p = llvm.alloca %one x !llvm.array<4 x i8> {alignment = 4 : i64} : (i64) -> !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.store %x, %p : i32, !llvm.ptr
  llvm.br ^bb3
^bb2:
  llvm.store %y, %p : i8, !llvm.ptr
  llvm.br ^bb3
^bb3:
  %v = llvm.load %p : !llvm.ptr -> i8
  %q = llvm.getelementptr %p[1] : (!llvm.ptr) -> !llvm.ptr, i8
  "llvm.intr.memcpy"(%out, %q, %three) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.return %v : i8
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.alloca") && !got.contains("memcpy"), "{got}");
        assert!(got.contains("llvm.trunc") && got.contains("llvm.lshr"), "{got}");
    }
}

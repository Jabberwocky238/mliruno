//! 别名分析：两处访存会不会碰到同一块内存。和 verify 同级的独立一层，GVN、LICM、DSE 等需要"这次写会不会改到那次读"
//! 的 pass 都经这里问，不各自判断。
//!
//! 输入只有两样：
//! - 访存事实：op 定义里声明的 [`MemAccess`]（`traits(Reads(..), Writes(..), ..)`），经 [`AccessTable`] 按 op 名取；
//!   没声明、也没有 `NoMemoryEffect` 的 op 访存不明，按"什么都可能读写"处理。
//! - 函数本身：入口块参数与函数的参数属性（`llvm.noalias`）、`alloca` / 全局量、地址的派生关系。
//!
//! 判断（[`FuncAlias::alias`]）依次用到：
//! 1. 地址分解成"基对象 + 常量偏移"（顺着常量偏移的 `getelementptr` 走）。同一基对象按字节区间判断；
//! 2. 不同的 `alloca` / 全局量互不重叠；`alloca` 与函数参数不重叠；
//! 3. 没逃逸的 `alloca`（地址只被读写、`getelementptr` 用到）只经它自己派生的地址访问；
//! 4. `noalias` 参数：参数没逃逸时，经它访问的内存不经别的指针访问（同 LLVM 的 noalias 参数语义）；
//! 5. 别名域（内联 noalias 参数时生成的 `alias_scopes` / `noalias_scopes`）：一方所属的域全在另一方的"不重叠域"里
//!    时不重叠（同 LLVM ScopedNoAliasAA，不分 domain，偏保守）。

use alloc::vec;
use alloc::vec::Vec;

use crate::consts::ConstQuery;
use mlircontext::{ApInt, Attribute, Context, IdSet, OpId, RegionId, Str, Traits, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{Access, AccessResource, AccessSize, Def, Entry, MemAccess, SsaCfg, Table, Typed};

mod layout;

pub(crate) use layout::{agg, ext, gep_offset, is_llvm_ptr, size_align, size_of, split_top, struct_layout, Agg, LlvmLayout, MlirDefaultLayout, StructLayout};

/// 访存事实的登记表：op 名 → 声明了 [`MemAccess`] 的 op 类型
#[derive(Default)]
pub(crate) struct AccessTable {
    table: Table<dyn Handler>,
}

/// 表里的一项：取出具体 op 结构体后调 [`MemAccess::mem_access`]
trait Handler: Send + Sync {
    fn accesses(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Access>) -> bool;
}

impl<T: for<'a> mlircontext::Op<'a> + MemAccess> Handler for Typed<T> {
    fn accesses(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Access>) -> bool {
        let Some(acc) = ssa.op(op).get::<T>().and_then(|t| t.mem_access(ssa, op)) else { return false };
        out.extend(acc);
        true
    }
}

impl<T: for<'a> mlircontext::Op<'a> + MemAccess + 'static> Entry<T> for dyn Handler {
    fn entry() -> alloc::boxed::Box<Self> {
        alloc::boxed::Box::new(Typed::<T>::new())
    }
}

impl AccessTable {
    /// 登记了上游方言里声明了访存事实的 op
    pub(crate) fn upstream() -> Self {
        let mut table: Table<dyn Handler> = Table::new();
        table.add::<llvm::LoadOp>().add::<llvm::StoreOp>().add::<llvm::MemcpyOp>().add::<llvm::MemmoveOp>().add::<llvm::MemsetOp>();
        table.add::<llvm::MemcpyInlineOp>().add::<llvm::MemsetInlineOp>();
        Self { table }
    }

    /// `op` 的访存；访存不明时为 `None`（`NoMemoryEffect` 的 op 为空）
    pub(crate) fn of(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Access>> {
        let data = ssa.op(op).data();
        if ctx.has_trait(data, Traits::NO_MEMORY_EFFECT) {
            return Some(Vec::new());
        }
        let mut out = Vec::new();
        self.table.get(data.name())?.accesses(ssa, op, &mut out).then_some(out)
    }
}

/// 两处访存的关系
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AliasResult {
    /// 一定不重叠
    No,
    /// 可能重叠
    May,
    /// 同一地址、同样大小
    Must,
}

/// 地址的基对象
#[derive(Debug, Clone, PartialEq, Eq)]
enum Base {
    /// `alloca` 的结果
    Alloca(ValueId),
    /// 全局量（`addressof` 的符号名）
    Global(Str<'static>),
    /// 函数参数（入口块的参数）
    Arg(ValueId),
    /// 别的值（读出来的指针、块参数等）
    Other(ValueId),
    /// 不特定的位置（访存事实里没有地址：`ReadsAny` / `WritesAny` 等）
    Unknown,
}

/// 一处访存的位置：基对象、相对它的字节偏移（不是常量时为 `None`）、字节数（不知道时为 `None`）
#[derive(Debug, Clone)]
pub(crate) struct MemLoc {
    base: Base,
    off: Option<i64>,
    size: Option<u64>,
}

impl MemLoc {
    /// 同一基对象、同一常量偏移
    pub(crate) fn same(&self, other: &MemLoc) -> bool {
        self.base == other.base && self.off.is_some() && self.off == other.off
    }

    /// 基对象是没逃逸的 `alloca` 或没逃逸的 noalias 参数：调用、访存不明的 op 拿不到它的地址，改不到它
    pub(crate) fn is_private(&self, fa: &FuncAlias) -> bool {
        match self.base {
            Base::Alloca(a) => !fa.escaped.contains(&a),
            Base::Arg(a) => fa.noalias.contains(&a),
            _ => false,
        }
    }
}

/// 一个函数（region）里的别名分析：建一次，之后的查询不改 IR
pub(crate) struct FuncAlias {
    ptr_bits: u32,
    /// 函数参数
    args: Vec<ValueId>,
    /// 带 `llvm.noalias` 且没逃逸的参数
    noalias: IdSet<ValueId>,
    /// 逃逸了的 `alloca`
    escaped: IdSet<ValueId>,
    /// 一定能访问的字节数：带 `llvm.dereferenceable` 的参数、常量大小的 `alloca`
    deref: Vec<(ValueId, u64)>,
}

impl FuncAlias {
    /// 函数 `func` 的第 `region` 个 region（通常是函数体）；指针宽 `ptr_bits` 位
    pub(crate) fn new(ssa: &SsaCfg<'_>, func: OpId, r: RegionId, ptr_bits: u32) -> Self {
        let args: Vec<ValueId> = ssa.region(r).blocks().first().map_or_else(Vec::new, |&b| ssa.block(b).args().to_vec());
        let mut escaped = IdSet::default();
        let mut deref = Vec::new();
        for &b in ssa.region(r).blocks() {
            for o in ssa.block(b).ops() {
                let Some(al) = ssa.op(o).get::<llvm::AllocaOp>() else { continue };
                let a = ssa.op(o).result(0);
                if escapes(ssa, a) {
                    escaped.insert(a);
                }
                let elem = match &al.elem_type {
                    Attribute::Type(t) => size_of(&LlvmLayout { ptr_bits }, t),
                    _ => None,
                };
                if let (Some(e), Some(n)) = (elem, ssa.const_int(al.array_size).and_then(ApInt::as_i64).and_then(|n| u64::try_from(n).ok())) {
                    deref.push((a, e.saturating_mul(n)));
                }
            }
        }
        let mut noalias = IdSet::default();
        if let Some(f) = ssa.op(func).get::<llvm::LLVMFuncOp>() {
            for (i, &a) in args.iter().enumerate() {
                if arg_has(&f.arg_attrs, i, "llvm.noalias") && !escapes(ssa, a) {
                    noalias.insert(a);
                }
                if let Some(n) = arg_int(&f.arg_attrs, i, "llvm.dereferenceable") {
                    deref.push((a, n));
                }
            }
        }
        Self { ptr_bits, args, noalias, escaped, deref }
    }

    /// 地址 `p` 处 `size` 字节的位置
    fn loc_at(&self, ssa: &SsaCfg<'_>, mut p: ValueId, size: Option<u64>) -> MemLoc {
        let mut off = Some(0i64);
        while let Some(g) = ssa.value(p).defining::<llvm::GEPOp>() {
            off = match (off, gep_offset(ssa, &g, &LlvmLayout { ptr_bits: self.ptr_bits })) {
                (Some(a), Some(d)) => a.checked_add(d),
                _ => None,
            };
            p = g.base;
        }
        let base = if ssa.value(p).defining::<llvm::AllocaOp>().is_some() {
            Base::Alloca(p)
        } else if let Some(a) = ssa.value(p).defining::<llvm::AddressOfOp>() {
            match &a.global_name {
                Attribute::SymbolRef(path) => Base::Global(Str::from(path.iter().map(|s| s.trim_matches('"')).collect::<Vec<_>>().join("::"))),
                _ => Base::Other(p),
            }
        } else if matches!(ssa.value(p).def(), Def::Arg(..)) && self.args.contains(&p) {
            Base::Arg(p)
        } else {
            Base::Other(p)
        };
        MemLoc { base, off, size }
    }

    /// 一处访存的位置
    pub(crate) fn loc(&self, ssa: &SsaCfg<'_>, a: &Access) -> MemLoc {
        let size = match &a.size {
            AccessSize::Type(t) => size_of(&LlvmLayout { ptr_bits: self.ptr_bits }, t),
            AccessSize::Bytes(v) => ssa.const_int(*v).and_then(ApInt::as_i64).and_then(|n| u64::try_from(n).ok()),
            AccessSize::Fixed(n) => *n,
            AccessSize::Whole => None,
        };
        let Some(addr) = a.addr else { return MemLoc { base: Base::Unknown, off: None, size: None } };
        let mut l = self.loc_at(ssa, addr, size);
        l.off = l.off.and_then(|o| o.checked_add(a.offset));
        if a.size == AccessSize::Whole {
            l.off = None;
        }
        l
    }

    /// 地址 `p` 的基对象上不知道偏移、大小的位置（副作用里只给了地址的写）
    pub(crate) fn base_of(&self, ssa: &SsaCfg<'_>, p: ValueId) -> MemLoc {
        MemLoc { off: None, size: None, ..self.loc_at(ssa, p, None) }
    }

    /// 两个位置的关系
    pub(crate) fn alias_loc(&self, a: &MemLoc, b: &MemLoc) -> AliasResult {
        // 区间末尾；溢出时算不知道
        let end = |off: i64, size: u64| i64::try_from(size).ok().and_then(|s| off.checked_add(s));
        if a.base == b.base {
            return match (a.off, a.size, b.off, b.size) {
                (Some(x), Some(m), Some(y), Some(n)) if x == y && m == n => AliasResult::Must,
                (Some(x), Some(m), Some(y), Some(n)) if end(y, n).is_some_and(|e| x >= e) || end(x, m).is_some_and(|e| y >= e) => AliasResult::No,
                _ => AliasResult::May,
            };
        }
        let identified = |x: &Base| matches!(x, Base::Alloca(_) | Base::Global(_));
        let no = match (&a.base, &b.base) {
            _ if identified(&a.base) && identified(&b.base) => true,
            (Base::Alloca(_), Base::Arg(_)) | (Base::Arg(_), Base::Alloca(_)) => true,
            // 没逃逸的 `alloca` 只经它自己的地址访问
            (Base::Alloca(x), _) | (_, Base::Alloca(x)) if !self.escaped.contains(x) => true,
            // 没逃逸的 noalias 参数：经它访问的内存不经别的指针访问
            (Base::Arg(x), _) | (_, Base::Arg(x)) if self.noalias.contains(x) => true,
            _ => false,
        };
        if no { AliasResult::No } else { AliasResult::May }
    }

    /// 两处访存的关系（含别名域）
    pub(crate) fn alias(&self, ssa: &SsaCfg<'_>, a: &Access, b: &Access) -> AliasResult {
        // 易变状态只与易变状态冲突
        if (a.resource == AccessResource::Volatile) != (b.resource == AccessResource::Volatile) {
            return AliasResult::No;
        }
        if scoped_no_alias(a, b) || scoped_no_alias(b, a) {
            return AliasResult::No;
        }
        self.alias_loc(&self.loc(ssa, a), &self.loc(ssa, b))
    }

    /// 位置 `l` 一定能访问（读它不会出错，可以提前读）：基对象是一定能访问的参数 / `alloca`，且区间在范围内
    pub(crate) fn dereferenceable(&self, l: &MemLoc) -> bool {
        let (Base::Alloca(v) | Base::Arg(v)) = l.base else { return false };
        let (Some(off), Some(size)) = (l.off, l.size) else { return false };
        let Some(&(_, n)) = self.deref.iter().find(|(x, _)| *x == v) else { return false };
        off >= 0 && (off as u64).checked_add(size).is_some_and(|end| end <= n)
    }

    /// 访存不明的 op（调用等）可能改到位置 `l`：没逃逸的 `alloca`、noalias 参数改不到
    pub(crate) fn unknown_clobbers(&self, l: &MemLoc) -> bool {
        !l.is_private(self)
    }
}

/// `a` 所属的域全在 `b` 的不重叠域里
fn scoped_no_alias(a: &Access, b: &Access) -> bool {
    let (Some(Attribute::Array(sc)), Some(Attribute::Array(na))) = (&a.alias_scopes, &b.noalias_scopes) else { return false };
    !sc.is_empty() && sc.iter().all(|s| na.contains(s))
}

/// 指针 `a`（或由它常量偏移派生的地址）被读写、`getelementptr` 以外的 op 用到：地址逃逸了
fn escapes(ssa: &SsaCfg<'_>, a: ValueId) -> bool {
    let mut work = vec![a];
    while let Some(v) = work.pop() {
        for u in ssa.value(v).uses() {
            if let Some(g) = ssa.op(u.op).get::<llvm::GEPOp>() {
                if g.base == v && !g.dynamic_indices.contains(&v) {
                    work.push(ssa.op(u.op).result(0));
                    continue;
                }
            } else if let Some(l) = ssa.op(u.op).get::<llvm::LoadOp>() {
                if l.addr == v {
                    continue;
                }
            } else if let Some(s) = ssa.op(u.op).get::<llvm::StoreOp>() {
                if s.addr == v && s.value != v {
                    continue;
                }
            }
            return true;
        }
    }
    false
}

/// 第 `i` 个参数有属性 `name`
fn arg_has(attrs: &Option<Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(all)) = attrs else { return false };
    let Some(Attribute::Dict(d)) = all.get(i) else { return false };
    d.iter().any(|n| &*n.name == name)
}

/// 第 `i` 个参数的整数属性 `name`
fn arg_int(attrs: &Option<Attribute<'_>>, i: usize, name: &str) -> Option<u64> {
    let Some(Attribute::Array(all)) = attrs else { return None };
    let Some(Attribute::Dict(d)) = all.get(i) else { return None };
    match d.iter().find(|n| &*n.name == name)?.value.as_ref()? {
        Attribute::Int { lit, .. } => lit.trim().parse().ok(),
        _ => None,
    }
}

/// 分支 `br` 经第 `succ` 个后继传过去的值（`llvm.br` / `llvm.cond_br`）
fn branch_operands(ssa: &SsaCfg<'_>, br: OpId, succ: usize) -> Option<Vec<ValueId>> {
    if let Some(b) = ssa.op(br).get::<llvm::BrOp>() {
        return Some(b.dest_operands);
    }
    let c = ssa.op(br).get::<llvm::CondBrOp>()?;
    Some(if succ == 0 { c.true_dest_operands } else { c.false_dest_operands })
}

/// 指针背后的对象（上游 `getUnderlyingObjectSet`）：穿过 gep、select、块参数（取各前驱传来的值）；op 的结果是对象；
/// 没有前驱的块参数（函数参数）走不下去，返回 `None`
pub(crate) fn underlying_objects(ssa: &SsaCfg<'_>, p: ValueId) -> Option<Vec<ValueId>> {
    let mut out = Vec::new();
    let mut seen: IdSet<ValueId> = IdSet::default();
    let mut work = vec![p];
    while let Some(v) = work.pop() {
        if !seen.insert(v) {
            continue;
        }
        match ssa.value(v).def() {
            Def::Result(d, _) => {
                if let Some(g) = ssa.op(d).get::<llvm::GEPOp>() {
                    work.push(g.base);
                } else if let Some(sel) = ssa.op(d).get::<llvm::SelectOp>() {
                    work.push(sel.true_value);
                    work.push(sel.false_value);
                } else {
                    out.push(v);
                }
            }
            Def::Arg(b, i) => {
                let preds = ssa.block(b).preds();
                if preds.is_empty() {
                    return None;
                }
                for u in preds {
                    work.push(*branch_operands(ssa, u.op, u.index as usize)?.get(i as usize)?);
                }
            }
            Def::Forward => return None,
        }
    }
    Some(out)
}

/// 常量下标的 `getelementptr` 的字节偏移；布局与指针宽度有关（类型里有指针）或溢出时为 `None`
pub(crate) fn const_offset(ssa: &SsaCfg<'_>, g: &llvm::GEPOp) -> Option<i64> {
    let a = gep_offset(ssa, g, &LlvmLayout { ptr_bits: 32 })?;
    (gep_offset(ssa, g, &LlvmLayout { ptr_bits: 64 })? == a).then_some(a)
}

/// 指针 `p` 拆成基址 + 常量字节偏移：越过 [`const_offset`] 算得出的 `getelementptr`，溢出时停下
pub(crate) fn decompose(ssa: &SsaCfg<'_>, mut p: ValueId) -> (ValueId, i64) {
    let mut off = 0i64;
    while let Some(g) = ssa.value(p).defining::<llvm::GEPOp>() {
        let Some(sum) = const_offset(ssa, &g).and_then(|d| off.checked_add(d)) else { break };
        off = sum;
        p = g.base;
    }
    (p, off)
}

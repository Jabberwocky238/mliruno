//! 别名分析：两处访存会不会碰到同一块内存。和 verify 同级的独立一层，GVN、LICM、DSE 等需要"这次写会不会改到那次读"
//! 的 pass 都经这里问，不各自判断。
//!
//! 输入只有两样：
//! - 访存事实：op 定义里声明的 [`mlirformat::MemAccess`]（`traits(Reads(..), Writes(..), ..)`），经注册表 `Dialects::mem_access` 取；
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

use core::marker::PhantomData;
use alloc::vec;
use alloc::vec::Vec;

use crate::consts::ConstQuery;
use crate::layout::{gep_offset_of, size_of, LlvmLayout, PtrWidth, P32, P64};
use mlircontext::{Attr, AttrData, BlockId, IdSet, OpId, RegionId, Sym, ValueId, Context};
use mlirformat::ApInt;
use mlirformat::dialects::llvm;
use mlircontext::{Def, StaticSingleAssignment};
use mlirformat::{Access, AccessResource, AccessSize};

/// 沿地址算术往上找基址的步数上限：走不到的块里可以有首尾相接的 `getelementptr` 环（那里不要求支配），不设上限会死循环
const MAX_CHAIN: usize = 64;

mod machine;
mod reach;
mod uses;

pub(crate) use uses::{libc_args, ordered, plain_store_of, root_alloca, uses_of, PtrUse, UseKind};

pub(crate) use reach::{clobbers, reaching, same_gep, Clobber};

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
    Global(Sym),
    /// 函数参数（入口块的参数）
    Arg(ValueId),
    /// 别的值（读出来的指针、块参数等）
    Other(ValueId),
    /// 不特定的位置（访存事实里没有地址：`ReadsAny` / `WritesAny` 等）
    Unknown,
    /// 机器层的帧：进入函数时的 sp（`sp_in`）之下本函数的帧对象
    Frame,
    /// 由 `llvm.load` 读出来的指针
    Loaded(ValueId),
    /// 本函数里新分配的对象：`__rust_alloc` / `__rust_alloc_zeroed` / `malloc` / `calloc` 的结果
    Fresh(ValueId),
    /// 空指针（`llvm.mlir.zero`）：经它访问是未定义行为，与什么都不重叠（开关同 [`Base::Fresh`]）
    Null,
}

/// 一处访存的位置：基对象、相对它的字节偏移（不是常量时为 `None`）、字节数（不知道时为 `None`）
#[derive(Debug, Clone)]
pub(crate) struct MemLoc {
    base: Base,
    off: Option<i64>,
    size: Option<u64>,
    /// 基对象是 `select` / 块参数时它可能指向的各个对象（[`underlying_objects`]）；空为只有 `base`
    objs: Vec<Base>,
}

impl MemLoc {
    /// 同一基对象、同一常量偏移
    pub(crate) fn same(&self, other: &MemLoc) -> bool {
        self.base == other.base && self.off.is_some() && self.off == other.off
    }

    /// 基对象是没逃逸的 `alloca` 或没逃逸的 noalias 参数：调用、访存不明的 op 拿不到它的地址，改不到它
    pub(crate) fn is_private<P: PtrWidth>(&self, fa: &FuncAlias<P>) -> bool {
        self.objects().iter().all(|b| match b {
            Base::Alloca(a) => !fa.escaped.contains(a),
            Base::Arg(a) => fa.noalias.contains(a),
            _ => false,
        })
    }

    /// 可能指向的对象
    fn objects(&self) -> &[Base] {
        if self.objs.is_empty() { core::slice::from_ref(&self.base) } else { &self.objs }
    }
}

/// 一个函数（region）里的别名分析：建一次，之后的查询不改 IR
pub(crate) struct FuncAlias<P = P64> {
    width: PhantomData<fn() -> P>,
    /// 函数参数
    args: Vec<ValueId>,
    /// 带 `llvm.noalias` 且没逃逸的参数
    noalias: IdSet<ValueId>,
    /// 逃逸了的 `alloca`
    escaped: IdSet<ValueId>,
    /// 一定能访问的字节数：带 `llvm.dereferenceable` 的参数、常量大小的 `alloca`
    deref: Vec<(ValueId, u64)>,
    /// 逃逸了、但只是传给了直接调用里不被捕获（`llvm.nocapture`）的参数的 `alloca`：只有拿到它的那次调用改得到它
    passed: IdSet<ValueId>,
    /// 逃逸了的 `alloca` 的捕获点（见 [`FuncAlias::captured_at`]）
    caps: Vec<Captures>,
    /// 建表时函数体的块（捕获点、查询点按所在的函数体块算；不在里面的块当作已捕获）
    body: IdSet<BlockId>,
}

/// 指针（逃逸了的 `alloca`、内联进来的 `noalias` 参数）的捕获点
pub(crate) struct Captures {
    ptr: ValueId,
    /// 捕获它的 op（见 [`Captures::of`]；在嵌套 region 里时取函数体块里的祖先）与所在的函数体块
    ops: Vec<(BlockId, OpId)>,
    /// 从捕获点所在块的后继出发走得到的块：到了这些块它都已经被捕获（包括经回边绕回捕获点所在块）
    after: IdSet<BlockId>,
}

impl<P: PtrWidth> FuncAlias<P> {
    /// 函数 `func` 的第 `region` 个 region（通常是函数体）；指针宽 `P::BITS` 位
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, func: OpId, r: RegionId) -> Self {
        let ctx = ssa.ctx();
        let args: Vec<ValueId> = ssa.region(r).blocks().first().map_or_else(Vec::new, |&b| ssa.block(b).args().to_vec());
        let mut escaped = IdSet::default();
        let mut passed = IdSet::default();
        let mut deref = Vec::new();
        // 调用点上的参数属性看 llvm-function-attrs 标的 llvm.nocapture
        for &b in ssa.region(r).blocks() {
            for o in ssa.block(b).ops() {
                let Some(elem) = llvm::AllocaOp::elem_type_of(ssa, o) else { continue };
                let a = ssa.op(o).results()[0];
                if escapes(ssa, a) {
                    escaped.insert(a);
                    if only_passed(ssa, a, true) {
                        passed.insert(a);
                    }
                }
                let elem = match ctx.attr_data(elem) {
                    AttrData::Type(t) => size_of(ctx, &LlvmLayout::<P>::new(), *t),
                    _ => None,
                };
                if let (Some(e), Some(n)) = (elem, llvm::AllocaOp::array_size_of(ssa, o).and_then(|n| ssa.const_int(n)).and_then(ApInt::as_i64).and_then(|n| u64::try_from(n).ok())) {
                    deref.push((a, e.saturating_mul(n)));
                }
            }
        }
        let mut noalias = IdSet::default();
        if let Some(attrs) = llvm::LLVMFuncOp::arg_attrs_of(ssa, func) {
            for (i, &a) in args.iter().enumerate() {
                if arg_has(ctx, Some(attrs), i, "llvm.noalias") && !escapes(ssa, a) {
                    noalias.insert(a);
                }
                if let Some(n) = arg_int(ctx, Some(attrs), i, "llvm.dereferenceable") {
                    deref.push((a, n));
                }
            }
        }
        let mut body = IdSet::default();
        let mut caps = Vec::new();
        if !escaped.is_empty() {
            body = ssa.region(r).blocks().iter().copied().collect();
            for &a in &escaped {
                if let Some(c) = Captures::of(ssa, &body, a) {
                    caps.push(c);
                }
            }
        }
        Self { width: PhantomData, args, noalias, escaped, deref, passed, caps, body }
    }

    /// 逃逸了的 `alloca` `a` 到 op `at`（执行它之前，含 `at` 本身拿到地址的情形）时可能已经被捕获：`at` 所在的函数体块从某个
    /// 捕获点走得到，或同一块里有捕获点在它前面（或就是它）。没记捕获点（开关关着、捕获点不在函数体块里）时一律算已捕获。
    /// 同 LLVM 的 EarliestEscapeInfo：没被捕获之前，不由它派生的指针都指不到它——要指到它，先得有把它的地址存走 / 转整数 /
    /// 经 select、块参数传出去的 op，那个 op 支配那个指针的定义，也就在 `at` 之前或走得到 `at` 的块里
    fn captured_at(&self, ssa: &StaticSingleAssignment<'_>, a: ValueId, at: OpId) -> bool {
        self.caps.iter().find(|c| c.ptr == a).is_none_or(|c| c.before(ssa, &self.body, at))
    }

    /// 记了捕获点（有逃逸了的 `alloca`）：调用方据此决定要不要先算位置再问 [`Self::uncaptured_write`]
    pub(crate) fn early_escape(&self) -> bool {
        !self.caps.is_empty()
    }

    /// 位置 `l` 指向的对象都是到 op `at` 时还没被捕获的 `alloca`（没逃逸的也算）：`at` 经不由它们派生的指针、或访存不明时
    /// 都碰不到 `l`（没记捕获点时为假）
    fn uncaptured_at(&self, ssa: &StaticSingleAssignment<'_>, l: &MemLoc, at: OpId) -> bool {
        !self.caps.is_empty()
            && l.objects().iter().all(|b| match b {
                Base::Alloca(a) => !self.escaped.contains(a) || !self.captured_at(ssa, *a, at),
                _ => false,
            })
    }

    /// op `at` 的写 `w`（位置 `lw`，没给就现算）改不到位置 `l`：`l` 的对象都是到 `at` 时还没被捕获的 `alloca`，且 `w` 的地址
    /// 不由它们派生（没记捕获点时为假）
    pub(crate) fn uncaptured_write(&self, ssa: &StaticSingleAssignment<'_>, w: &Access, lw: Option<&MemLoc>, at: OpId, l: &MemLoc) -> bool {
        if !self.uncaptured_at(ssa, l, at) {
            return false;
        }
        let computed;
        let lw = match lw {
            Some(x) => x,
            None => {
                computed = self.loc(ssa, w);
                &computed
            }
        };
        let mine: Vec<ValueId> = l.objects().iter().filter_map(|b| if let Base::Alloca(a) = b { Some(*a) } else { None }).collect();
        lw.objects().iter().all(|b| match b {
            Base::Alloca(a) => !mine.contains(a),
            // 基址链太长（loc_at 只走 MAX_CHAIN 步）时停在中途的派生地址：一路往上看是不是落到它们上
            Base::Other(v) => !derived_from(ssa, *v, &mine),
            _ => true,
        })
    }

    /// 地址 `p` 处 `size` 字节的位置
    fn loc_at(&self, ssa: &StaticSingleAssignment<'_>, mut p: ValueId, size: Option<u64>) -> MemLoc {
        let mut off = Some(0i64);
        for _ in 0..MAX_CHAIN {
            // getelementptr 按字段直接读（不转整个结构体）
            let gep = ssa.value(p).defining_op().and_then(|d| Some((d, llvm::GEPOp::base_of(ssa, d)?)));
            let (base, d) = if let Some((d, base)) = gep {
                (base, gep_offset_of(ssa, d, &LlvmLayout::<P>::new()))
            } else if let Some((b, k)) = machine::derive(ssa, p) {
                (b, Some(k))
            } else {
                break;
            };
            off = off.zip(d).and_then(|(a, d)| a.checked_add(d));
            p = base;
        }
        let base = self.classify(ssa, p);
        // 看穿 select 与块参数（各个来源的偏移不同，只用来判断基对象是否不同）
        let objs = match base {
            Base::Other(_) => underlying_objects(ssa, p).filter(|o| o.len() > 1 || o.first() != Some(&p)).map_or_else(Vec::new, |o| o.into_iter().map(|v| self.classify(ssa, v)).collect()),
            _ => Vec::new(),
        };
        MemLoc { base, off, size, objs }
    }

    /// 值 `p` 作为基对象的种类
    fn classify(&self, ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Base {
        let ctx = ssa.ctx();
        if let Some(b) = machine::root(ssa, p) {
            b
        } else if ssa.value(p).defining::<llvm::AllocaOp>().is_some() {
            Base::Alloca(p)
        } else if let Some(a) = ssa.value(p).defining::<llvm::AddressOfOp>() {
            match ctx.attr_data(a.global_name) {
                AttrData::SymbolRef(path) => Base::Global(ctx.sym(&path.iter().map(|s| ctx.sym_str(*s).trim_matches('"')).collect::<Vec<_>>().join("::"))),
                _ => Base::Other(p),
            }
        } else if matches!(ssa.value(p).def(), Def::Arg(..)) && self.args.contains(&p) {
            Base::Arg(p)
        } else if ssa.value(p).defining::<llvm::LoadOp>().is_some() {
            Base::Loaded(p)
        } else if ssa.value(p).defining::<llvm::ZeroOp>().is_some() {
            Base::Null
        } else if ssa.value(p).defining::<llvm::CallOp>().is_some_and(|c| is_allocator(ctx, &c.callee)) {
            Base::Fresh(p)
        } else {
            Base::Other(p)
        }
    }

    /// 一处访存的位置
    pub(crate) fn loc(&self, ssa: &StaticSingleAssignment<'_>, a: &Access) -> MemLoc {
        let ctx = ssa.ctx();
        let size = match &a.size {
            AccessSize::Type(t) => size_of(ctx, &LlvmLayout::<P>::new(), *t),
            AccessSize::Bytes(v) => ssa.const_int(*v).and_then(ApInt::as_i64).and_then(|n| u64::try_from(n).ok()),
            AccessSize::Fixed(n) => *n,
            AccessSize::Whole => None,
        };
        let Some(addr) = a.addr else { return MemLoc { base: Base::Unknown, off: None, size: None, objs: Vec::new() } };
        let mut l = self.loc_at(ssa, addr, size);
        l.off = l.off.and_then(|o| o.checked_add(a.offset));
        if a.size == AccessSize::Whole {
            l.off = None;
        }
        l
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
        let identified = |x: &Base| matches!(x, Base::Alloca(_) | Base::Global(_) | Base::Frame | Base::Fresh(_));
        // 两个不同的基对象不重叠；看穿 select / 块参数时要求两边的每一对对象都不重叠
        let disjoint = |x: &Base, y: &Base| {
            x != y
                && match (x, y) {
                    _ if identified(x) && identified(y) => true,
                    (Base::Null, _) | (_, Base::Null) => true,
                    // 参数指向的内存在进函数前就有，不会是本函数里才分配的
                    (Base::Fresh(_), Base::Arg(_)) | (Base::Arg(_), Base::Fresh(_)) => true,
                    // 只传给过不被捕获的参数的 alloca：地址从没存进内存，读出来的指针指不到它
                    (Base::Alloca(v), Base::Loaded(_)) | (Base::Loaded(_), Base::Alloca(v)) if self.passed.contains(v) => true,
                    // 参数指不到本函数新开的栈对象
                    (Base::Alloca(_) | Base::Frame, Base::Arg(_)) | (Base::Arg(_), Base::Alloca(_) | Base::Frame) => true,
                    // 没逃逸的 `alloca` 只经它自己的地址访问
                    (Base::Alloca(v), _) | (_, Base::Alloca(v)) if !self.escaped.contains(v) => true,
                    // 没逃逸的 noalias 参数：经它访问的内存不经别的指针访问
                    (Base::Arg(v), _) | (_, Base::Arg(v)) if self.noalias.contains(v) => true,
                    _ => false,
                }
        };
        if a.objects().iter().all(|x| b.objects().iter().all(|y| disjoint(x, y))) { AliasResult::No } else { AliasResult::May }
    }

    /// 两处访存的关系（含别名域）
    pub(crate) fn alias(&self, ssa: &StaticSingleAssignment<'_>, a: &Access, b: &Access) -> AliasResult {
        self.alias_at(ssa, a, None, b)
    }

    /// 同 [`Self::alias`]，`a` 的位置 `la` 已经算好（[`Self::loc`]）时不再重算：GVN 一次写对每个已知值各问一次
    pub(crate) fn alias_at(&self, ssa: &StaticSingleAssignment<'_>, a: &Access, la: Option<&MemLoc>, b: &Access) -> AliasResult {
        self.alias_with(ssa, a, la, b, None)
    }

    /// 同 [`Self::alias_at`]，`b` 的位置 `lb` 也可以先算好（同一个访问对一串写逐个问时只算一次，见 [`Self::untouched`]）
    pub(crate) fn alias_with(&self, ssa: &StaticSingleAssignment<'_>, a: &Access, la: Option<&MemLoc>, b: &Access, lb: Option<&MemLoc>) -> AliasResult {
        let ctx = ssa.ctx();
        // 易变状态只与易变状态冲突
        if (a.resource == AccessResource::Volatile) != (b.resource == AccessResource::Volatile) {
            return AliasResult::No;
        }
        if scoped_no_alias(ctx, a, b) || scoped_no_alias(ctx, b, a) {
            return AliasResult::No;
        }
        let la = match la {
            Some(l) => l.clone(),
            None => self.loc(ssa, a),
        };
        let lb = match lb {
            Some(l) => l.clone(),
            None => self.loc(ssa, b),
        };
        match self.alias_loc(&la, &lb) {
            AliasResult::May if self.block_args_disjoint(ssa, &la, &lb) => AliasResult::No,
            r => r,
        }
    }

    /// 两个位置的基址是同一个块的两个参数，且每条入边上送进来的两个地址（加上各自的偏移）都不重叠：这两个位置
    /// 不重叠——两个参数总是从同一条边同时取值（同 LLVM BasicAA 的 `aliasPHI` 对同块两个 phi 逐个前驱比较；只看
    /// 一层，送进来的值不再往上追块参数）。sort 分区循环里的 `gap` / `right` 两个游标：进循环时是 v+8 / v+16，回边上
    /// 是 right+8 / right+16，每圈 right 处的读不会被 gap 处的写改到
    fn block_args_disjoint(&self, ssa: &StaticSingleAssignment<'_>, a: &MemLoc, b: &MemLoc) -> bool {
        let (Base::Other(x), Base::Other(y), Some(ox), Some(oy)) = (&a.base, &b.base, a.off, b.off) else { return false };
        let (Def::Arg(bx, ix), Def::Arg(by, iy)) = (ssa.value(*x).def(), ssa.value(*y).def()) else { return false };
        if bx != by || ix == iy {
            return false;
        }
        let preds = ssa.block(bx).preds();
        !preds.is_empty()
            && preds.iter().all(|u| {
                let Some(ops) = branch_operands(ssa, u.op, u.index as usize) else { return false };
                let (Some(&vx), Some(&vy)) = (ops.get(ix as usize), ops.get(iy as usize)) else { return false };
                let shift = |mut l: MemLoc, o: i64| {
                    l.off = l.off.and_then(|k| k.checked_add(o));
                    l
                };
                let (lx, ly) = (shift(self.loc_at(ssa, vx, a.size), ox), shift(self.loc_at(ssa, vy, b.size), oy));
                self.alias_loc(&lx, &ly) == AliasResult::No
            })
    }

    /// 位置 `l` 一定能访问（读它不会出错，可以提前读）：基对象是一定能访问的参数 / `alloca`，且区间在范围内
    pub(crate) fn dereferenceable(&self, l: &MemLoc) -> bool {
        let (Some(off), Some(size)) = (l.off, l.size) else { return false };
        let (Base::Alloca(v) | Base::Arg(v)) = l.base else { return false };
        let Some(&(_, n)) = self.deref.iter().find(|(x, _)| *x == v) else { return false };
        off >= 0 && (off as u64).checked_add(size).is_some_and(|end| end <= n)
    }

    /// 访存不明的 op（调用等）可能改到位置 `l`：没逃逸的 `alloca`、noalias 参数改不到
    pub(crate) fn unknown_clobbers(&self, l: &MemLoc) -> bool {
        !l.is_private(self)
    }

    /// 访存不明的 op `o` 可能改到位置 `l`：同 [`Self::unknown_clobbers`]，另外只传给了不被捕获的参数的 `alloca`
    /// 只有 `o` 自己拿到了它（操作数里有由它派生的地址）时才改得到
    pub(crate) fn op_clobbers(&self, ssa: &StaticSingleAssignment<'_>, o: OpId, l: &MemLoc) -> bool {
        if l.is_private(self) {
            return false;
        }
        if self.passed.is_empty() {
            return true;
        }
        let given = |a: ValueId| ssa.op(o).operands().iter().any(|&v| self.loc_at(ssa, v, None).objects().contains(&Base::Alloca(a)));
        !l.objects().iter().all(|b| match b {
            Base::Alloca(a) => !self.escaped.contains(a) || (self.passed.contains(a) && !given(*a)),
            Base::Arg(a) => self.noalias.contains(a),
            _ => false,
        })
    }
}

/// 被调者是分配函数（同 LLVM MemoryBuiltins 认的 `__rust_alloc` 等）：返回的是新对象
fn is_allocator(ctx: &Context, callee: &Option<Attr>) -> bool {
    let Some(AttrData::SymbolRef(path)) = callee.map(|x| ctx.attr_data(x)) else { return false };
    let Some(name) = path.last() else { return false };
    let name = ctx.sym_str(*name).trim_matches('"');
    ["___rust_alloc", "___rust_alloc_zeroed"].iter().any(|s| name.ends_with(s)) || matches!(name, "malloc" | "calloc" | "__rust_alloc" | "__rust_alloc_zeroed")
}

/// `a` 所属的域全在 `b` 的不重叠域里
fn scoped_no_alias(ctx: &Context, a: &Access, b: &Access) -> bool {
    let (Some(AttrData::Array(sc)), Some(AttrData::Array(na))) = (a.alias_scopes.map(|x| ctx.attr_data(x)), b.noalias_scopes.map(|x| ctx.attr_data(x))) else { return false };
    !sc.is_empty() && sc.iter().all(|s| na.contains(s))
}

/// 指针 `a`（或由它派生的地址）除了作读写的地址、`getelementptr` 的基址以外还有别的用处：地址逃逸了
fn escapes(ssa: &StaticSingleAssignment<'_>, a: ValueId) -> bool {
    uses_of(ssa, a, &LlvmLayout::<P64>::new()).iter().any(|u| !matches!(u.kind, UseKind::Load { .. } | UseKind::Store { .. } | UseKind::Gep))
}

/// 逃逸了的 `alloca` `a` 的逃逸用处都是调用的实参，且调用点上对应的参数标了 `llvm.nocapture`。
/// `through_args`（LOADPTR 开着时）：作分支操作数传进块参数也不算逃逸，接着看那个块参数的用处（同 LLVM 判捕获时
/// 穿过 phi）。kern::map：HashMap::entry 的 Vacant 路把 map 经块参数传给 insert（items / growth_left 的读写）
fn only_passed(ssa: &StaticSingleAssignment<'_>, a: ValueId, through_args: bool) -> bool {
    let mut work = vec![a];
    let mut seen: IdSet<ValueId> = IdSet::default();
    while let Some(p) = work.pop() {
        if !seen.insert(p) {
            continue;
        }
        for u in uses_of(ssa, p, &LlvmLayout::<P64>::new()) {
            if !matches!(u.kind, UseKind::Other) {
                continue;
            }
            if nocapture_args(ssa, u.op, u.ptr) {
                continue;
            }
            // 分支把它送进后继的块参数：那些块参数接着看
            let succs = ssa.op(u.op).successors().to_vec();
            if !through_args || succs.is_empty() || ssa.op(u.op).operands().iter().filter(|&&x| x == u.ptr).count() == 0 {
                return false;
            }
            let mut found = false;
            for (s, &b) in succs.iter().enumerate() {
                let Some(ops) = branch_operands(ssa, u.op, s) else { return false };
                for (i, &x) in ops.iter().enumerate() {
                    if x == u.ptr {
                        let Some(&arg) = ssa.block(b).args().get(i) else { return false };
                        work.push(arg);
                        found = true;
                    }
                }
            }
            // 作了分支的条件 / 别的非块参数操作数
            if !found || ssa.op(u.op).operands().iter().filter(|&&x| x == u.ptr).count() != succs.iter().enumerate().map(|(s, _)| branch_operands(ssa, u.op, s).map_or(0, |o| o.iter().filter(|&&x| x == u.ptr).count())).sum::<usize>() {
                return false;
            }
        }
    }
    true
}

/// op `o` 所在的函数体块，以及它在那个块里的祖先（就是它自己或包着它的 op）
fn body_pos(ssa: &StaticSingleAssignment<'_>, body: &IdSet<BlockId>, o: OpId) -> Option<(BlockId, OpId)> {
    let mut cur = o;
    for _ in 0..64 {
        let b = ssa.op(cur).parent_block()?;
        if body.contains(&b) {
            return Some((b, cur));
        }
        cur = ssa.op(cur).parent_op()?;
    }
    None
}

impl Captures {
    /// 指针 `p` 在函数体块 `body` 里的捕获点：[`escapes`] 认作逃逸的用处里真会把地址传出去的。不算的（同 LLVM 的
    /// `DetermineUseCaptureKind`）：`lifetime.start` / `end`、返回值没人用的复制 / 填充、比较、只作 `llvm.nocapture` 实参的调用。
    /// 有捕获点不在函数体块里、或多过 [`MAX_CAPTURES`] 处时不记（当作处处已捕获）。regex_lite epsilon_closure：循环头里的
    /// `lifetime.start` 不能算捕获，真正的捕获只在拼 panic 参数的冷块
    pub(crate) fn of(ssa: &StaticSingleAssignment<'_>, body: &IdSet<BlockId>, p: ValueId) -> Option<Self> {
        let mut ops = Vec::new();
        for u in uses_of(ssa, p, &LlvmLayout::<P64>::new()) {
            if matches!(u.kind, UseKind::Load { .. } | UseKind::Store { .. } | UseKind::Gep | UseKind::Lifetime | UseKind::Copy { call: false, .. } | UseKind::Set { call: false, .. })
                || ssa.op(u.op).is::<llvm::ICmpOp>()
                || nocapture_args(ssa, u.op, u.ptr)
            {
                continue;
            }
            if ops.len() == MAX_CAPTURES {
                return None;
            }
            ops.push(body_pos(ssa, body, u.op)?);
        }
        let mut after: IdSet<BlockId> = IdSet::default();
        let mut work: Vec<BlockId> = ops.iter().flat_map(|&(b, _)| block_succs(ssa, b)).collect();
        while let Some(b) = work.pop() {
            if after.insert(b) {
                work.extend(block_succs(ssa, b));
            }
        }
        Some(Self { ptr: p, ops, after })
    }

    /// 哪里都没被捕获
    pub(crate) fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// 执行到 `at` 时（含 `at` 本身拿到地址的情形）可能已经被捕获
    pub(crate) fn before(&self, ssa: &StaticSingleAssignment<'_>, body: &IdSet<BlockId>, at: OpId) -> bool {
        let Some((b, at)) = body_pos(ssa, body, at) else { return true };
        self.after.contains(&b) || self.ops.iter().any(|&(cb, o)| cb == b && (o == at || ssa.op(o).is_before(at)))
    }
}

/// 一个指针至多记这么多处捕获点：每次查询要逐个看
const MAX_CAPTURES: usize = 32;

/// `o` 是直接用 `p` 作实参的调用，且调用点上对应的参数都标了 `llvm.nocapture`
fn nocapture_args(ssa: &StaticSingleAssignment<'_>, o: OpId, p: ValueId) -> bool {
    let Some(args) = llvm::CallOp::callee_operands_of(ssa, o) else { return false };
    let attrs = llvm::CallOp::arg_attrs_of(ssa, o);
    let mut at = args.iter().enumerate().filter(|&(_, &x)| x == p).peekable();
    at.peek().is_some() && at.all(|(i, _)| arg_has(ssa.ctx(), attrs, i, "llvm.nocapture"))
}

/// 块 `b` 的后继
fn block_succs(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Vec<BlockId> {
    ssa.block(b).last_op().map_or_else(Vec::new, |t| ssa.op(t).successors().to_vec())
}

/// 地址 `v` 沿 gep 基址（及机器层派生地址）往上落到 `roots` 里的某个上；走不完（超过上限）时算是
fn derived_from(ssa: &StaticSingleAssignment<'_>, mut v: ValueId, roots: &[ValueId]) -> bool {
    for _ in 0..4096 {
        if roots.contains(&v) {
            return true;
        }
        if let Some(g) = ssa.value(v).defining::<llvm::GEPOp>() {
            v = g.base;
        } else if let Some((b, _)) = machine::derive(ssa, v) {
            v = b;
        } else {
            return false;
        }
    }
    true
}

/// 第 `i` 个参数有属性 `name`
pub(crate) fn arg_has(ctx: &Context, attrs: Option<Attr>, i: usize, name: &str) -> bool {
    let Some(AttrData::Array(all)) = attrs.map(|x| ctx.attr_data(x)) else { return false };
    let Some(AttrData::Dict(d)) = all.get(i).map(|x| ctx.attr_data(*x)) else { return false };
    d.iter().any(|n| ctx.sym_str(n.0) == name)
}

/// 第 `i` 个参数的整数属性 `name`
fn arg_int(ctx: &Context, attrs: Option<Attr>, i: usize, name: &str) -> Option<u64> {
    let Some(AttrData::Array(all)) = attrs.map(|x| ctx.attr_data(x)) else { return None };
    let Some(AttrData::Dict(d)) = all.get(i).map(|x| ctx.attr_data(*x)) else { return None };
    match ctx.attr_data(d.iter().find(|n| ctx.sym_str(n.0) == name)?.1) {
        a @ AttrData::Int { .. } => a.as_i64().and_then(|v| u64::try_from(v).ok()),
        _ => None,
    }
}

/// 分支 `br` 经第 `succ` 个后继传过去的值（`llvm.br` / `llvm.cond_br`）
fn branch_operands(ssa: &StaticSingleAssignment<'_>, br: OpId, succ: usize) -> Option<Vec<ValueId>> {
    if let Some(b) = ssa.op(br).get::<llvm::BrOp>() {
        return Some(b.dest_operands);
    }
    let c = ssa.op(br).get::<llvm::CondBrOp>()?;
    Some(if succ == 0 { c.true_dest_operands } else { c.false_dest_operands })
}

/// 指针背后的对象（上游 `getUnderlyingObjectSet`）：穿过 gep、select、块参数（取各前驱传来的值）；op 的结果是对象；
/// 没有前驱的块参数（函数参数）走不下去，返回 `None`
pub(crate) fn underlying_objects(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Option<Vec<ValueId>> {
    let mut out = Vec::new();
    let mut seen: IdSet<ValueId> = IdSet::default();
    let mut work = vec![p];
    while let Some(v) = work.pop() {
        if !seen.insert(v) {
            continue;
        }
        match ssa.value(v).def() {
            Def::Result(d, _) => {
                // 只要基址 / 两个分支值：按字段直接读，不转整个结构体
                if let Some(base) = llvm::GEPOp::base_of(ssa, d) {
                    work.push(base);
                } else if let (Some(t), Some(f)) = (llvm::SelectOp::true_value_of(ssa, d), llvm::SelectOp::false_value_of(ssa, d)) {
                    work.push(t);
                    work.push(f);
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
            Def::Forward(_) => return None,
        }
    }
    Some(out)
}

/// 常量下标的 `getelementptr` 的字节偏移；布局与指针宽度有关（类型里有指针）或溢出时为 `None`
pub(crate) fn const_offset(ssa: &StaticSingleAssignment<'_>, gep: OpId) -> Option<i64> {
    let a = gep_offset_of(ssa, gep, &LlvmLayout::<P32>::new())?;
    (gep_offset_of(ssa, gep, &LlvmLayout::<P64>::new())? == a).then_some(a)
}

/// 指针 `p` 拆成基址 + 常量字节偏移：越过 [`const_offset`] 算得出的 `getelementptr`，溢出时停下
pub(crate) fn decompose(ssa: &StaticSingleAssignment<'_>, mut p: ValueId) -> (ValueId, i64) {
    let mut off = 0i64;
    for _ in 0..MAX_CHAIN {
        // 按字段直接读（不转整个结构体）
        let Some((d, base)) = ssa.value(p).defining_op().and_then(|d| Some((d, llvm::GEPOp::base_of(ssa, d)?))) else { break };
        let Some(sum) = const_offset(ssa, d).and_then(|x| off.checked_add(x)) else { break };
        off = sum;
        p = base;
    }
    (p, off)
}

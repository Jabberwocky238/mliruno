//! 把 [`StaticSingleAssignment`] 打印成 IR 文字：打印器 [`Printer`]。
//!
//! custom 形式由每个 op 结构体的 [`IRPrint`](crate::IRPrint) 打印（经注册表 `Op::from_op` 取得结构体）；
//! 通用格式与 `mlir-opt --mlir-print-op-generic` 逐字节一致。值与块的命名照 MLIR 的 `SSANameState`
//! （借鉴旧 mliruno mlirformat 的 `Canon`）。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write;

use functable::Executor;
use mlircontext::{Attr, BlockId, Context, Def, Id, IdMap, IdSet, OpId, RegionId, StaticSingleAssignment, Sym, Ty, ValueId, TypeTrait};
use smallvec::SmallVec;
use crate::alias::{Aliases, Mark};
use crate::Dialects;

impl Dialects {
    /// 把整个 IR 打印出来：`generic` 为真时用通用格式，否则用各 op 的 custom 形式。其余选项见 [`print_with`](Self::print_with)
    pub fn print(&self, (exec, ctx): (&(impl Executor + Sync), &Context), ssa: &StaticSingleAssignment<'_>, generic: bool) -> String {
        self.print_with((exec, ctx), ssa, &PrintFlags { generic, ..PrintFlags::default() })
    }

    /// 按 `flags` 把整个 IR 打印出来。
    ///
    /// custom 形式下 op 必须已注册且能转成其结构体；否则该 op 退回通用格式。
    ///
    /// 多线程执行器下，op 很多的块（如模块里的成千上万个函数）分段并行打印，再按原顺序拼接。
    pub fn print_with(&self, (exec, ctx): (&(impl Executor + Sync), &Context), ssa: &StaticSingleAssignment<'_>, flags: &PrintFlags<'_>) -> String {
        let generic = flags.generic;
        let run = |tasks: Vec<PrintTask<'_>>| exec.scope(|s| tasks.into_iter().for_each(|t| _ = s.execute(t, None)));
        let par: Option<Parallel<'_>> = (exec.threads() > 1).then_some((exec.threads(), &run));
        let names = Names::new(self, ssa, generic, par.is_some() && !generic, flags.nameloc_as_prefix);
        let lines: Vec<usize> = match (flags.debuginfo, flags.source) {
            (true, Some((_, text))) => core::iter::once(0).chain(text.bytes().enumerate().filter(|(_, c)| *c == b'\n').map(|(i, _)| i + 1)).collect(),
            _ => Vec::new(),
        };
        let loc = Locs { on: flags.debuginfo, file: flags.source.map(|(f, _)| f), lines: &lines };
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic, ns: "builtin", par, loc, skip_regions: flags.skip_regions };
        let mut body = String::new();
        p.ops(ctx, ssa, ssa.cfg().top(), None, &mut body);
        let mut out = Aliases::new(ctx, !flags.local_scope).resolve(body);
        for r in ssa.cfg().resources() {
            if (r.dialect, r.key) == (Sym::EMPTY, Sym::EMPTY) {
                let _ = write!(out, "\n{{-#{}#-}}\n", r.value);
            }
        }
        out
    }

    /// 单独打印一个 op（不带缩进与换行；region 只写 `{...}`，属性与类型不用别名）：值名同整体打印时的名字
    /// （MLIR `Operation::print` 配 `OpPrintingFlags::skipRegions`）
    pub fn op_text(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> String {
        let names = Names::new(self, ssa, false, false, false);
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic: false, ns: "builtin", par: None, loc: Locs::OFF, skip_regions: true };
        let mut out = String::new();
        p.op_into(ctx, ssa, op, &mut out);
        String::from(Printer::plain(ctx, out).trim_end())
    }

    /// `values` 在 custom 形式打印时的名字（`%0`、`%arg1`、`%5#1`；MLIR 配 `AsmState` 的 `Value::printAsOperand`）
    pub fn value_names(&self, ssa: &StaticSingleAssignment<'_>, values: &[ValueId]) -> Vec<String> {
        let names = Names::new(self, ssa, false, false, false);
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic: false, ns: "builtin", par: None, loc: Locs::OFF, skip_regions: false };
        values.iter().map(|&v| p.value(v)).collect()
    }
}

impl Printer<'_> {
    /// 十进制写 `n`（不经格式化机制）
    pub(crate) fn push_u32(out: &mut String, mut n: u32) {
        let mut buf = [0u8; 10];
        let mut i = buf.len();
        loop {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        out.push_str(core::str::from_utf8(&buf[i..]).unwrap_or(""));
    }

    /// `name` 作值名时按 MLIR 的 `sanitizeIdentifier` 处理：开头是数字加 `_`，字母、数字、`$._-` 之外的字符变 `_`（连续的合成一个）
    fn sanitize(name: &str) -> String {
        let mut out = String::new();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            out.push('_');
        }
        for c in name.chars() {
            if c.is_ascii_alphanumeric() || "$._-".contains(c) {
                out.push(c);
            } else if !out.ends_with('_') {
                out.push('_');
            }
        }
        out
    }
}

/// 打印选项（mlir-opt 的 `OpPrintingFlags` 中支持的几项）
#[derive(Debug, Clone, Copy, Default)]
pub struct PrintFlags<'s> {
    /// 用通用格式（`--mlir-print-op-generic`）
    pub generic: bool,
    /// 打印位置（`--mlir-print-debuginfo`）：每个 op 后写 `loc(#locN)`，别名定义在末尾；块参数与函数参数就地写 `loc(..)`。
    /// 不开时不打印任何位置（同 mlir-opt）
    pub debuginfo: bool,
    /// 读入的源文件（名字，全文）：没写 `loc(..)` 的读入 op 的位置按它算成 `"名字":行:列`；没有时（或不是读入的 op）为 `unknown`
    pub source: Option<(&'s str, &'s str)>,
    /// 值与块参数的名字优先取位置里的名字（`loc("name")`，`--mlir-use-nameloc-as-prefix`）
    pub nameloc_as_prefix: bool,
    /// 不用属性 / 类型别名，就地打印（`--mlir-print-local-scope`）
    pub local_scope: bool,
    /// region 只写 `{...}`，不打印里面的块（`--mlir-print-skip-regions`）
    pub skip_regions: bool,
}

/// 打印位置所需的状态
#[derive(Clone, Copy)]
struct Locs<'p> {
    on: bool,
    file: Option<&'p str>,
    /// 源文本每行的起点（字节偏移）
    lines: &'p [usize],
}

impl Locs<'_> {
    const OFF: Locs<'static> = Locs { on: false, file: None, lines: &[] };
}

impl Printer<'_> {
    /// 位置里的名字：`"name"` 或 `"name"(子位置)`（MLIR 的 `NameLoc`）；`"file":行:列` 等不是
    fn name_loc(loc: &str) -> Option<&str> {
        let body = loc.strip_prefix('"')?;
        let mut escaped = false;
        for (i, c) in body.char_indices() {
            match c {
                '\\' if !escaped => escaped = true,
                '"' if !escaped => {
                    let rest = &body[i + 1..];
                    return (rest.is_empty() || rest.starts_with('(')).then_some(&body[..i]);
                }
                _ => escaped = false,
            }
        }
        None
    }
}

/// 值与块的名字（MLIR 的 `SSANameState`）：region 在父 region 编完号后编号；通用格式下计数器一路递增，
/// custom 形式下每个 region 从压栈时的计数器开始；名字在本 region 及外层中唯一。
struct Names {
    /// 每个值的名字（不含 `%`），以及它在结果组中的位置（`%x#1`，[`NO_INDEX`] 为没有）：按 id 稠密存放，
    /// 百万级的值时比散列表省得多
    values: Dense<ValueId, (Name, u32)>,
    /// op 的结果组：按第一个结果索引，每组的名字与个数。只记多于一组的 op；一组的（绝大多数）由
    /// 第一个结果的名字与结果个数得出
    groups: IdMap<ValueId, SmallVec<[(Name, u32); 2]>>,
    /// [`Name::Text`] 的文字
    texts: Vec<String>,
    labels: IdMap<BlockId, String>,
    /// 块的前驱注释：`  // pred: ^bb0`
    preds: IdMap<BlockId, String>,
    next_value: u32,
    next_arg: u32,
    next_conflict: u32,
    used: IdSet<String>,
    /// `used` 中的名字按加入顺序，离开 region 时撤销
    taken: Vec<String>,
    /// 推迟到分段并行打印时再命名的块
    deferred: IdMap<BlockId, Seed>,
    /// 名字优先取位置里的名字（[`PrintFlags::nameloc_as_prefix`]）
    nameloc: bool,
}

/// 值的名字（不含 `%`）：多数是编号；文字名存在所属 [`Names`] 的 `texts` 里，这里只记下标
#[derive(Debug, Clone, Copy)]
enum Name {
    Num(u32),
    Text(u32),
}

impl Name {
    /// `names`：这个名字所属的命名表
    fn push(self, names: &Names, out: &mut String) {
        match self {
            Name::Num(n) => Printer::push_u32(out, n),
            Name::Text(i) => out.push_str(&names.texts[i as usize]),
        }
    }
}

/// 值在结果组中没有位置（不写 `#k`）
const NO_INDEX: u32 = u32::MAX;

/// 以 id 为键的稠密表：每段一行，行内按 id 的下标从 `base` 起连续存放
struct Dense<K, T> {
    segs: Vec<(u32, Vec<Option<T>>)>,
    _k: core::marker::PhantomData<K>,
}

impl<K, T> Default for Dense<K, T> {
    fn default() -> Self {
        Self { segs: Vec::new(), _k: core::marker::PhantomData }
    }
}

impl<K: Id, T: Copy> Dense<K, T> {
    fn get(&self, k: K) -> Option<T> {
        let (base, row) = self.segs.get(k.seg() as usize)?;
        let i = k.index().checked_sub(*base)?;
        row.get(i as usize).copied().flatten()
    }

    fn insert(&mut self, k: K, v: T) {
        let (seg, index) = (k.seg() as usize, k.index());
        if self.segs.len() <= seg {
            self.segs.resize_with(seg + 1, || (0, Vec::new()));
        }
        let (base, row) = &mut self.segs[seg];
        if row.is_empty() {
            *base = index;
        } else if index < *base {
            // 比已有的都靠前（region 按栈序命名，id 常常递减）：向前至少扩出一倍，摊还 O(1)
            let to = index.min(base.saturating_sub(row.len() as u32));
            let shift = (*base - to) as usize;
            row.splice(0..0, core::iter::repeat_n(None, shift));
            *base = to;
        }
        let i = (index - *base) as usize;
        if row.len() <= i {
            row.resize(i + 1, None);
        }
        row[i] = Some(v);
    }
}

/// 等待命名的 region：（region；入口块参数的名字与遮蔽的值；压栈时的计数器；父作用域的深度）
type Pending = (RegionId, EntryNames, (u32, u32, u32), usize);

/// op 给出的入口块参数名：（每个参数的名字，`None` 用 `%argN`；照抄名字的值，[`IRPrint::shadow_args`](crate::IRPrint::shadow_args)）
type EntryNames = (Vec<Option<String>>, Vec<ValueId>);

/// 推迟命名的块当时的状态：计数器，与可见的（本 region 及外层的）名字
struct Seed {
    counters: (u32, u32, u32),
    used: Vec<String>,
}

impl Printer<'_> {
    /// custom 形式下 op 给出的第 `i` 个 region 的入口块参数名与遮蔽的值
    fn arg_names(dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, generic: bool, op: OpId, i: usize) -> EntryNames {
        if generic {
            return (Vec::new(), Vec::new());
        }
        let o = ssa.op(op).data();
        dialects.entry(ssa.ctx(), o).map(|e| (e.arg_names(o, ssa, i), e.shadow_args(o, ssa, i))).unwrap_or_default()
    }
}

impl Names {
    fn empty() -> Self {
        Names {
            values: Dense::default(),
            groups: IdMap::default(),
            texts: Vec::new(),
            labels: IdMap::default(),
            preds: IdMap::default(),
            next_value: 0,
            next_arg: 0,
            next_conflict: 0,
            used: IdSet::default(),
            taken: Vec::new(),
            deferred: IdMap::default(),
            nameloc: false,
        }
    }

    /// 给整个 IR 命名。`par` 为真时（custom 形式、多线程），op 很多的块（[`PAR_MIN_OPS`]）里 op 的 region
    /// 不在这里命名，只记下当时的计数器与可见的名字（[`Seed`]），由分段并行打印的各段用 [`local`](Self::local) 自己命名：
    /// custom 形式下每个 region 从压栈时的计数器开始、名字只需在本 region 及外层中唯一，各段互不影响
    fn new(dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, generic: bool, par: bool, nameloc: bool) -> Self {
        let mut c = Names::empty();
        c.nameloc = nameloc;
        let top = ssa.cfg().top();
        for op in ssa.block(top).ops() {
            c.op(dialects, ssa, op, generic);
        }
        // （region；压栈时的计数器；父作用域的深度）
        let mut stack: Vec<Pending> = Vec::new();
        if par && ssa.block(top).len() >= PAR_MIN_OPS {
            c.deferred.insert(top, Seed { counters: (0, 0, 0), used: c.taken.clone() });
        } else {
            for op in ssa.block(top).ops() {
                for (i, r) in ssa.op(op).regions().iter().enumerate() {
                    stack.push((*r, Printer::arg_names(dialects, ssa, generic, op, i), (0, 0, 0), 0));
                }
            }
        }
        c.walk(dialects, ssa, generic, par, stack);
        c
    }

    /// 分段命名：`ops`（同一个被推迟的块中的一段 op）的 region，从 `seed` 记下的状态开始
    fn local(dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, generic: bool, nameloc: bool, ops: &[OpId], seed: &Seed) -> Self {
        let mut c = Names::empty();
        c.nameloc = nameloc;
        c.used = seed.used.iter().cloned().collect();
        c.taken = seed.used.clone();
        let mut stack: Vec<Pending> = Vec::new();
        for &op in ops {
            for (i, r) in ssa.op(op).regions().iter().enumerate() {
                stack.push((*r, Printer::arg_names(dialects, ssa, generic, op, i), seed.counters, 0));
            }
        }
        c.walk(dialects, ssa, generic, false, stack);
        c
    }

    /// 依次给栈里的 region 命名（region 在父 region 编完号后编号）；scopes：每个作用域在 `taken` 中的起点，
    /// 第 0 个是栈底已有的名字
    fn walk(&mut self, dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, generic: bool, par: bool, mut stack: Vec<Pending>) {
        let mut scopes: Vec<usize> = vec![0];
        while let Some((r, names, counters, parent)) = stack.pop() {
            if !generic {
                (self.next_value, self.next_arg, self.next_conflict) = counters;
            }
            while scopes.len() > parent + 1 {
                let mark = scopes.pop().unwrap_or(0);
                for name in self.taken.drain(mark..) {
                    self.used.remove(&name);
                }
            }
            scopes.push(self.taken.len());
            let depth = scopes.len() - 1;
            self.region(dialects, ssa, r, generic, &names);
            let now = (self.next_value, self.next_arg, self.next_conflict);
            for &b in ssa.region(r).blocks() {
                if par && ssa.block(b).len() >= PAR_MIN_OPS {
                    self.deferred.insert(b, Seed { counters: now, used: self.taken.clone() });
                    continue;
                }
                for op in ssa.block(b).ops() {
                    for (i, r) in ssa.op(op).regions().iter().enumerate() {
                        stack.push((*r, Printer::arg_names(dialects, ssa, generic, op, i), now, depth));
                    }
                }
            }
        }
    }

    /// 给 `r` 的块、块参数、op 结果编号
    fn region(&mut self, dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, r: RegionId, generic: bool, (arg_names, shadow): &EntryNames) {
        let ctx = ssa.ctx();
        let blocks = ssa.region(r).blocks();
        let mut preds: IdMap<BlockId, Vec<usize>> = IdMap::default();
        for (k, b) in blocks.iter().enumerate() {
            self.labels.insert(*b, format!("bb{k}"));
            for (j, a) in ssa.block(*b).args().iter().enumerate() {
                // 遮蔽：照抄外面那个值的名字（它所在的 region 先编号，已有名字）
                if k == 0
                    && let Some((name, NO_INDEX)) = shadow.get(j).and_then(|v| self.values.get(*v))
                {
                    self.values.insert(*a, (name, NO_INDEX));
                    continue;
                }
                let own = if k == 0 { arg_names.get(j).cloned().flatten() } else { None };
                let from_loc = if self.nameloc { ssa.block(*b).arg_loc(j).and_then(|l| Printer::name_loc(ctx.sym_str(l))) } else { None };
                let name = if let Some(n) = from_loc {
                    self.text(Printer::sanitize(n))
                } else if let Some(own) = own {
                    if own.is_empty() { self.number() } else { self.text(Printer::sanitize(&own)) }
                } else if k == 0 {
                    let name = format!("arg{}", self.next_arg);
                    self.next_arg += 1;
                    self.text(name)
                } else {
                    self.number()
                };
                self.values.insert(*a, (name, NO_INDEX));
            }
            for op in ssa.block(*b).ops() {
                self.op(dialects, ssa, op, generic);
                for s in ssa.op(op).successors() {
                    preds.entry(*s).or_default().push(k);
                }
            }
        }
        for (k, b) in blocks.iter().enumerate() {
            let mut from = preds.remove(b).unwrap_or_default();
            from.sort_unstable();
            let text = match from.as_slice() {
                [] if k == 0 => String::new(),
                [] => String::from("  // no predecessors"),
                [p] => format!("  // pred: ^bb{p}"),
                many => format!("  // {} preds: {}", many.len(), many.iter().map(|p| format!("^bb{p}")).collect::<Vec<_>>().join(", ")),
            };
            self.preds.insert(*b, text);
        }
    }

    /// 给 `op` 的结果命名：custom 形式下用结构体给出的名字（`getAsmResultNames`），否则第一个结果编号、其余同组
    fn op(&mut self, dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, op: OpId, generic: bool) {
        let (ctx, o) = (ssa.ctx(), ssa.op(op).data());
        let results = o.results();
        let n = results.len();
        if n == 0 {
            return;
        }
        let mut own = if generic { Vec::new() } else { dialects.entry(ctx, o).map(|e| e.result_names(o, ssa)).unwrap_or_default() };
        // 位置里的名字顶替 op 给的名字；op 没给名字时用作第一个结果的名字（MLIR `numberValuesInOp`）
        if let Some(n) = if self.nameloc { o.loc().and_then(|l| Printer::name_loc(ctx.sym_str(l))) } else { None } {
            if own.iter().all(Option::is_none) {
                own = vec![Some(String::from(n))];
            } else {
                for x in own.iter_mut().flatten() {
                    *x = String::from(n);
                }
            }
        }
        // 常见情形：没有自定义名字，全部结果一组、编号（不建临时表）
        if own.iter().all(Option::is_none) {
            let head = self.number();
            for (k, v) in results.iter().enumerate() {
                self.values.insert(*v, (head, if n > 1 { k as u32 } else { NO_INDEX }));
            }
            return;
        }
        let mut starts = vec![0usize];
        let mut heads: Vec<Option<Name>> = vec![None; n];
        for (k, name) in own.into_iter().enumerate().take(n) {
            let Some(name) = name else { continue };
            heads[k] = Some(if name.is_empty() { self.number() } else { self.text(Printer::sanitize(&name)) });
            if k > 0 {
                starts.push(k);
            }
        }
        if heads[0].is_none() {
            heads[0] = Some(self.number());
        }
        let mut groups = SmallVec::new();
        for (g, s) in starts.iter().enumerate() {
            let end = starts.get(g + 1).copied().unwrap_or(n);
            let head = heads[*s].unwrap_or(Name::Num(0));
            for (k, v) in results.iter().enumerate().take(end).skip(*s) {
                let index = if n > 1 && end - s != 1 { (k - s) as u32 } else { NO_INDEX };
                self.values.insert(*v, (head, index));
            }
            groups.push((head, (end - s) as u32));
        }
        if groups.len() > 1 {
            self.groups.insert(results[0], groups);
        }
    }

    /// 取一个不重名的文字名
    fn text(&mut self, name: String) -> Name {
        let name = self.unique(name);
        self.texts.push(name);
        Name::Text((self.texts.len() - 1) as u32)
    }

    fn number(&mut self) -> Name {
        let n = self.next_value;
        self.next_value += 1;
        Name::Num(n)
    }

    /// `name`，已被占用时为 `name_<k>`（MLIR 的 `uniqueValueName`）
    fn unique(&mut self, name: String) -> String {
        let name = if self.used.contains(&name) {
            loop {
                let probe = format!("{name}_{}", self.next_conflict);
                self.next_conflict += 1;
                if !self.used.contains(&probe) {
                    break probe;
                }
            }
        } else {
            name
        };
        self.used.insert(name.clone());
        self.taken.push(name.clone());
        name
    }
}

/// 分段并行打印的一段
type PrintTask<'t> = Box<dyn FnOnce() + Send + 't>;

/// 有几个线程，与把一批任务跑完的办法。由入口的执行器给出：打印器要传给每个 op 的 `dyn` 打印函数，不能带执行器的类型
type Parallel<'p> = (usize, &'p (dyn Fn(Vec<PrintTask<'_>>) + Sync));

/// 打印器：op 的 [`IRPrint`](crate::IRPrint) 用它取值的名字、打印 region。
#[derive(Clone, Copy)]
pub struct Printer<'p> {
    names: &'p Names,
    /// 分段并行打印时这一段自己的名字（先查它，再查 `names`）
    local: Option<&'p Names>,
    dialects: &'p Dialects,
    /// 当前 op 所在的缩进
    indent: usize,
    generic: bool,
    /// 当前 op 的 region 中 op 的默认方言
    ns: &'p str,
    /// 还可以分段并行：只在最外面一层并行，任务里的打印器为 `None`
    par: Option<Parallel<'p>>,
    /// 打印位置（[`PrintFlags::debuginfo`]）
    loc: Locs<'p>,
    /// region 只写 `{...}`（[`PrintFlags::skip_regions`]）
    skip_regions: bool,
}

/// 块里至少这么多 op 才分段并行打印
const PAR_MIN_OPS: usize = 64;

impl<'p> Printer<'p> {
    /// 省掉方言前缀的类型 `T`（MLIR 的 `printStrippedAttrOrType`）：`!llvm.ptr<3>` 写成 `<3>`；
    /// 去掉前缀后什么都不剩（或不是 `T`）时写完整类型
    pub fn type_stripped<T: TypeTrait>(ctx: &Context, t: Ty) -> String {
        let s = Printer::ty(ctx, t);
        match s.find('<') {
            Some(i) if s[1..i].split_once('.') == Some((T::DIALECT, T::NAME)) => String::from(&s[i..]),
            _ => s,
        }
    }


    fn pad(&self, out: &mut String, indent: usize) {
        const SPACES: &str = "                                                                ";
        let mut n = indent;
        while n > 0 {
            let k = n.min(SPACES.len());
            out.push_str(&SPACES[..k]);
            n -= k;
        }
    }

    /// 换行并缩进到当前 op 的缩进再加 `extra` 格（多行的 custom 形式用，如 `cf.switch` 的各分支）
    pub fn newline(&self, extra: usize) -> String {
        let mut out = String::from("\n");
        self.pad(&mut out, self.indent + extra);
        out
    }

    /// 值的名字：`%0`、`%arg1`、`%c0_i32`、`%5#1`
    pub fn value(&self, v: ValueId) -> String {
        let mut out = String::with_capacity(8);
        self.push_value(&mut out, v);
        out
    }

    /// 把值的名字写进 `out`（不另外分配）
    fn push_value(&self, out: &mut String, v: ValueId) {
        match self.name_of(v) {
            Some((names, (name, k))) => {
                out.push('%');
                name.push(names, out);
                if k != NO_INDEX {
                    out.push('#');
                    Printer::push_u32(out, k);
                }
            }
            None => out.push_str("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    /// 值的名字与它所属的命名表：先查这一段自己的，再查全局的
    fn name_of(&self, v: ValueId) -> Option<(&'p Names, (Name, u32))> {
        if let Some(l) = self.local {
            if let Some(e) = l.values.get(v) {
                return Some((l, e));
            }
        }
        self.names.values.get(v).map(|e| (self.names, e))
    }

    /// 以 `, ` 分隔的值
    pub fn values(&self, vs: &[ValueId]) -> String {
        let mut out = String::with_capacity(vs.len() * 6);
        for (i, v) in vs.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            self.push_value(&mut out, *v);
        }
        out
    }

    /// 后继块与不带类型的块参数：`^bb1` / `^bb1(%a, %b)`
    pub fn successor_args(&self, b: BlockId, args: &[ValueId]) -> String {
        if args.is_empty() { self.label(b) } else { format!("{}({})", self.label(b), self.values(args)) }
    }

    /// 后继块与带类型的块参数：`^bb1` / `^bb1(%a, %b : t, u)`
    pub fn successor_typed_args(&self, ssa: &StaticSingleAssignment<'_>, b: BlockId, vs: &[ValueId]) -> String {
        if vs.is_empty() {
            return self.label(b);
        }
        format!("{}({} : {})", self.label(b), self.values(vs), Printer::tys(ssa.ctx(), vs.iter().map(|v| ssa.value(*v).ty())))
    }

    /// 块的标签：`^bb1`
    pub fn label(&self, b: BlockId) -> String {
        let name = self.local.and_then(|l| l.labels.get(&b)).or_else(|| self.names.labels.get(&b)).map_or("INVALIDBLOCK", |s| s);
        let mut out = String::with_capacity(name.len() + 1);
        out.push('^');
        out.push_str(name);
        out
    }

    /// 属性字典 ` {a = 1, b}`（去掉 `elided` 中的名字；没有剩余则为空串）
    pub fn attr_dict(&self, ctx: &Context, attrs: &[(Sym, Attr)], elided: &[&str]) -> String {
        let mut kept = attrs.iter().map(|&(n, a)| (ctx.sym_str(n), a)).filter(|(n, _)| !elided.contains(n)).peekable();
        if kept.peek().is_none() {
            return String::new();
        }
        let mut out = String::from(" {");
        Printer::write_named(&mut out, ctx, kept);
        out.push('}');
        out
    }

    /// 包住一段不计入别名统计的文字（mlir-opt 打印 region 参数的属性时不统计别名，如带函数体的 `func.func` 的参数属性）；
    /// 其中的片段若在别处计入了统计，仍会换成别名
    pub fn unvisited(&self, text: &str) -> String {
        if self.generic || text.is_empty() {
            return String::from(text);
        }
        let mut out = String::with_capacity(text.len() + 4);
        Mark::Unseen.put(&mut out);
        out.push_str(text);
        Mark::Seen.put(&mut out);
        out
    }

    /// 同 [`attr_dict`](Self::attr_dict)，前面带 ` attributes`
    pub fn attributes(&self, ctx: &Context, attrs: &[(Sym, Attr)], elided: &[&str]) -> String {
        let d = self.attr_dict(ctx, attrs, elided);
        if d.is_empty() { d } else { format!(" attributes{d}") }
    }

    /// 换行、缩进一层后写 `(%a: t, ..) { .. }`：入口块参数写在 region 之前（如 linalg.map / reduce 的长形式）
    pub fn region_with_signature(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> String {
        let inner = Printer { indent: self.indent + 2, ..*self };
        let args: Vec<String> = ssa.region(r).blocks().first().map(|b| ssa.block(*b).args().iter().map(|a| format!("{}: {}", self.value(*a), Printer::ty(ctx, ssa.value(*a).ty()))).collect()).unwrap_or_default();
        let mut out = String::from("\n");
        self.pad(&mut out, self.indent + 2);
        out.push_str(&format!("({}) ", args.join(", ")));
        out.push_str(&inner.region(ctx, ssa, r, false));
        out
    }

    /// 同 [`region`](Self::region)，但省略隐式终结符：最后一个块末尾的 `terminator` 不带 operand、属性时不打印
    pub fn region_eliding(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId, entry_args: bool, terminator: &str) -> String {
        let elided = ssa.region(r).blocks().last().and_then(|b| ssa.block(*b).last_op()).filter(|o| {
            let op = ssa.op(*o).data();
            ssa.op(*o).name() == terminator && op.operands().is_empty() && op.attrs().is_empty() && op.props().iter().all(Option::is_none) && op.results().is_empty()
        });
        self.region_skip(ctx, ssa, r, entry_args, elided)
    }

    /// 一个 region：`{\n..\n<缩进>}`。`entry_args` 为假时不打印入口块的参数与标签（参数已写在 region 之前）
    pub fn region(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId, entry_args: bool) -> String {
        self.region_skip(ctx, ssa, r, entry_args, None)
    }

    fn region_skip(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId, entry_args: bool, skip: Option<OpId>) -> String {
        if self.skip_regions {
            return String::from("{...}");
        }
        let mut out = String::from("{\n");
        let inner = Printer { indent: self.indent + 2, ..*self };
        for (k, b) in ssa.region(r).blocks().iter().enumerate() {
            let args = ssa.block(*b).args();
            let empty = ssa.block(*b).len() == 0;
            let header = if k > 0 {
                true
            } else if self.generic {
                !args.is_empty() || empty
            } else {
                entry_args && !args.is_empty()
            };
            if header {
                self.pad(&mut out, self.indent);
                out.push_str(&self.label(*b));
                if !args.is_empty() {
                    let parts: Vec<String> = args
                        .iter()
                        .map(|a| {
                            format!("{}: {}{}", self.value(*a), Printer::ty(ssa.ctx(), ssa.value(*a).ty()), self.arg_loc(ssa, *a))
                        })
                        .collect();
                    let _ = write!(out, "({})", parts.join(", "));
                }
                out.push(':');
                if let Some(p) = self.local.and_then(|l| l.preds.get(b)).or_else(|| self.names.preds.get(b)) {
                    out.push_str(p);
                }
                out.push('\n');
            }
            inner.ops(ctx, ssa, *b, skip, &mut out);
        }
        self.pad(&mut out, self.indent);
        out.push('}');
        out
    }

    /// 块 `b` 中的 op（跳过 `skip`）依次写进 `out`；op 多且执行器多线程时分段并行
    fn ops(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, b: BlockId, skip: Option<OpId>, out: &mut String) {
        let Some((threads, run)) = self.par.filter(|_| ssa.block(b).len() >= PAR_MIN_OPS) else {
            for o in ssa.block(b).ops() {
                if Some(o) != skip {
                    self.op_into(ctx, ssa, o, out);
                }
            }
            return;
        };
        let ops: Vec<OpId> = ssa.block(b).ops().filter(|&o| Some(o) != skip).collect();
        let serial = Printer { par: None, ..*self };
        let serial = &serial;
        // 命名时推迟了这个块：每段先给自己的 op 的 region 命名（并在段内释放）
        let seed = self.names.deferred.get(&b);
        // 段数取线程数的若干倍，让各段耗时不均时也能摊平
        let chunk = ops.len().div_ceil(threads * 8).max(1);
        let mut parts: Vec<String> = ops.chunks(chunk).map(|_| String::new()).collect();
        let tasks = ops.chunks(chunk).zip(&mut parts).map(|(os, part)| {
            let task = move || {
                let local = seed.map(|seed| Names::local(serial.dialects, ssa, serial.generic, serial.names.nameloc, os, seed));
                let p = Printer { local: local.as_ref().or(serial.local), ..*serial };
                for &o in os {
                    p.op_into(ctx, ssa, o, part);
                }
            };
            Box::new(task) as PrintTask<'_>
        });
        run(tasks.collect());
        out.reserve(parts.iter().map(String::len).sum());
        for part in parts {
            out.push_str(&part);
        }
    }

    /// 一个 op 的整行（含缩进与换行），直接写进 `out`
    fn op_into(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        self.pad(out, self.indent);
        if self.loc.on {
            Mark::Op.put(out);
        }
        let o = ssa.op(op).data();
        if let Some(&first) = o.results().first() {
            let many = self.local.and_then(|l| l.groups.get(&first).map(|g| (l, g))).or_else(|| self.names.groups.get(&first).map(|g| (self.names, g)));
            let one;
            let (names, groups): (&Names, &[(Name, u32)]) = match many {
                Some((names, g)) => (names, g),
                None => match self.name_of(first) {
                    Some((names, (head, _))) => {
                        one = [(head, o.results().len() as u32)];
                        (names, &one)
                    }
                    None => (self.names, &[]),
                },
            };
            if !groups.is_empty() {
                for (i, (name, count)) in groups.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push('%');
                    name.push(names, out);
                    if *count > 1 {
                        let _ = write!(out, ":{count}");
                    }
                }
                out.push_str(" = ");
            }
        }
        self.op_inline_into(ctx, ssa, op, out);
        if self.loc.on {
            out.push_str(" loc(");
            Mark::Loc.put(out);
            self.op_loc(ssa, op, out);
            Mark::LocEnd.put(out);
            out.push(')');
        }
        out.push('\n');
    }

    /// `op` 的位置：写了 `loc(..)` 的照写；读入的按源文件算 `"名字":行:列`；其余 `unknown`
    fn op_loc(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        if let Some(l) = ssa.op(op).data().loc() {
            return Printer::write_raw(out, ssa.ctx(), ssa.ctx().sym_str(l));
        }
        match (self.loc.file, ssa.op(op).source_offset()) {
            (Some(file), Some(at)) if !self.loc.lines.is_empty() => {
                let line = self.loc.lines.partition_point(|&s| s <= at);
                let col = at - self.loc.lines[line - 1] + 1;
                let _ = write!(out, "\"{}\":{line}:{col}", file.replace('\\', "\\\\").replace('"', "\\\""));
            }
            _ => out.push_str("unknown"),
        }
    }

    /// 打印位置时块参数（及函数参数）后面的 ` loc(..)`（就地写，不取别名）；不打印位置时为空
    pub fn arg_loc(&self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> String {
        if !self.loc.on {
            return String::new();
        }
        let loc = match ssa.value(v).def() {
            Def::Arg(b, i) => ssa.block(b).arg_loc(i as usize),
            _ => None,
        };
        let mut out = String::from(" loc(");
        Printer::write_raw(&mut out, ssa.ctx(), loc.map_or("unknown", |l| ssa.ctx().sym_str(l)));
        out.push(')');
        out
    }

    /// 一个 op 本身（不含缩进、结果名与换行），如 `vector.mask` 在 `{ .. }` 里就地写出被遮罩的 op
    pub fn op_inline(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> String {
        let mut out = String::new();
        self.op_inline_into(ctx, ssa, op, &mut out);
        out
    }

    /// 同 [`op_inline`](Self::op_inline)，直接写进 `out`
    fn op_inline_into(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        let o = ssa.op(op).data();
        let entry = if self.generic { None } else { self.dialects.entry(ssa.ctx(), o).filter(|e| !self.dialects.writes_generic(e, o, ssa)) };
        let custom = entry.and_then(|e| {
            let inner = Printer { generic: false, ns: e.default_dialect, ..*self };
            e.print(o, ctx, ssa, &inner).map(|body| (e, body))
        });
        match custom {
            Some((e, body)) => {
                // 方言名与 op 名分两段写；同 MLIR 的 `OpState::printOpName`：只省掉一级（`transform.structured.match` 照写全名）；
                // 顶层的默认方言是 builtin（同 MLIR 打印器的 defaultDialectStack 初值），所以 module 在顶层、module 里省前缀，
                // 嵌在 gpu.module 等里照写 `builtin.module`
                let omit = !self.ns.is_empty() && e.dialect == self.ns && !e.name.contains('.');
                if !omit {
                    out.push_str(e.dialect);
                    out.push('.');
                }
                out.push_str(e.name);
                out.push_str(&body);
            }
            None => self.generic_body(ctx, ssa, op, out),
        }
    }

    /// 通用格式：`"name"(operands)[succ] <{props}> (regions) {attrs} : (types) -> types`
    fn generic_body(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        let o = ssa.op(op).data();
        let _ = write!(out, "\"{}\"({})", ctx.sym_str(o.name()), self.values(o.operands()));
        if !o.successors().is_empty() {
            let succ: Vec<String> = o.successors().iter().map(|b| self.label(*b)).collect();
            let _ = write!(out, "[{}]", succ.join(", "));
        }
        // 别名统计照 MLIR 的 `DummyAliasOperationPrinter::printGenericOp`：先 region，再操作数类型、结果类型，
        // 最后全部属性（properties 与可丢弃属性合并、按名字排序）；所以这里写出的属性与类型不计入，
        // 末尾按这个顺序补记一遍
        // properties 按名字有序（同 MLIR 的属性字典）
        let mut props: Vec<(&str, Attr)> = o.prop_list(ctx).collect();
        props.sort_by(|a, b| a.0.cmp(b.0));
        if !props.is_empty() {
            out.push(' ');
            Mark::Unseen.put(out);
            out.push_str("<{");
            Printer::write_named(out, ctx, props.iter().copied());
            out.push_str("}>");
            Mark::Seen.put(out);
        }
        if !o.regions().is_empty() {
            // 通用格式里的 op 不给 region 默认方言
            let inner = Printer { ns: "", ..*self };
            out.push_str(" (");
            for (i, r) in o.regions().iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&inner.region(ctx, ssa, *r, true));
            }
            out.push(')');
        }
        if !o.attrs().is_empty() {
            out.push(' ');
            Mark::Unseen.put(out);
            out.push('{');
            Printer::write_named(out, ctx, o.attr_list(ctx));
            out.push('}');
            Mark::Seen.put(out);
        }
        let inputs: Vec<_> = o.operands().iter().map(|v| ssa.value(*v).ty()).collect();
        let results: Vec<_> = o.results().iter().map(|v| ssa.value(*v).ty()).collect();
        out.push_str(" : ");
        Mark::Unseen.put(out);
        Printer::write_signature(out, ctx, &inputs, &results);
        Mark::Seen.put(out);
        let mut all: Vec<(&str, Attr)> = o.attr_list(ctx).collect();
        all.extend(props);
        all.sort_by(|a, b| a.0.cmp(b.0));
        Mark::Hide.put(out);
        inputs.iter().chain(&results).for_each(|&t| Printer::write_type(out, ctx, t));
        for (_, v) in all {
            if v != Attr::UNIT {
                Printer::write_attr(out, ctx, v);
            }
        }
        Mark::Show.put(out);
    }
}

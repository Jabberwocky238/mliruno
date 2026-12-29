//! 把 [`StaticSingleAssignment`] 打印成 IR 文字：打印器 [`Printer`]。
//!
//! custom 形式由每个 op 结构体的 [`IRPrint`](crate::IRPrint) 打印（经注册表 `Op::from_op` 取得结构体）；
//! 通用格式与 `mlir-opt --mlir-print-op-generic` 逐字节一致。值与块的命名照 MLIR 的 `SSANameState`
//! （借鉴旧 mliruno mlirformat 的 `Canon`）。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write;

use functable::{Executor, MultiThreadExecutor};
use mlircontext::{Attr, BlockId, Context, Def, Id, IdMap, IdSet, OpId, RegionId, StaticSingleAssignment, Sym, Ty, ValueId, TypeTrait};
use smallvec::SmallVec;
use crate::{Dialects, Location, Shaped};

impl Dialects {
    /// 把整个 IR 打印出来：`generic` 为真时用通用格式，否则用各 op 的 custom 形式。其余选项见 [`print_with`](Self::print_with)
    pub fn print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, generic: bool, exec: &MultiThreadExecutor) -> String {
        self.print_with(ctx, ssa, &PrintFlags { generic, ..PrintFlags::default() }, exec)
    }

    /// 按 `flags` 把整个 IR 打印出来。
    ///
    /// custom 形式下 op 必须已注册且能转成其结构体；否则该 op 退回通用格式。
    ///
    /// 多线程执行器下，op 很多的块（如模块里的成千上万个函数）分段并行打印，再按原顺序拼接。
    pub fn print_with(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, flags: &PrintFlags<'_>, exec: &MultiThreadExecutor) -> String {
        let generic = flags.generic;
        let par = exec.threads() > 1;
        let names = Names::new(self, ssa, generic, par && !generic, flags.nameloc_as_prefix);
        let lines: Vec<usize> = match (flags.debuginfo, flags.source) {
            (true, Some((_, text))) => core::iter::once(0).chain(text.bytes().enumerate().filter(|(_, c)| *c == b'\n').map(|(i, _)| i + 1)).collect(),
            _ => Vec::new(),
        };
        let loc = Locs { on: flags.debuginfo, file: flags.source.map(|(f, _)| f), lines: &lines };
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic, ns: "builtin", exec, par, loc, skip_regions: flags.skip_regions };
        let mut body = String::new();
        p.ops(ctx, ssa, ssa.cfg().top(), None, &mut body);
        let rules = if flags.local_scope { &[][..] } else { self.aliases() };
        let mut out = Printer::realias(rules, body, exec);
        for r in ssa.cfg().resources() {
            if (r.dialect, r.key) == (Sym::EMPTY, Sym::EMPTY) {
                let _ = write!(out, "\n{{-#{}#-}}\n", r.value);
            }
        }
        out
    }

    /// 单独打印一个 op（不带缩进与换行；region 只写 `{...}`，属性与类型不用别名）：值名同整体打印时的名字
    /// （MLIR `Operation::print` 配 `OpPrintingFlags::skipRegions`）
    pub fn op_text(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> String {
        let names = Names::new(self, ssa, false, false, false);
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic: false, ns: "builtin", exec, par: false, loc: Locs::OFF, skip_regions: true };
        let mut out = String::new();
        p.op_into(ctx, ssa, op, &mut out);
        String::from(Printer::realias(&[], out, exec).trim_end())
    }

    /// `values` 在 custom 形式打印时的名字（`%0`、`%arg1`、`%5#1`；MLIR 配 `AsmState` 的 `Value::printAsOperand`）
    pub fn value_names(&self, ssa: &StaticSingleAssignment<'_>, values: &[ValueId], exec: &MultiThreadExecutor) -> Vec<String> {
        let names = Names::new(self, ssa, false, false, false);
        let p = Printer { names: &names, local: None, dialects: self, indent: 0, generic: false, ns: "builtin", exec, par: false, loc: Locs::OFF, skip_regions: false };
        values.iter().map(|&v| p.value(v)).collect()
    }
}

/// 不计入别名统计的区间的起止标记（打印器内部用，最后去掉）
const UNVISITED_START: char = '\u{1}';
const UNVISITED_END: char = '\u{2}';
/// 只计入别名统计、不出现在输出里的区间的起止标记（通用格式的 op 按 MLIR 的统计顺序补记一遍属性与类型）
const VISIT_ONLY_START: char = '\u{3}';
const VISIT_ONLY_END: char = '\u{4}';
/// 去前缀打印的方言属性（`$scope` 只写 `<..>`）的标记，后接完整形式：取得到别名时换成别名（MLIR `printStrippedAttrOrType`
/// 先试 `printAlias`），否则去掉 `<` 前的前缀
const STRIPPED: u8 = 8;

impl Printer<'_> {
    /// `t[i]` 是 [`STRIPPED`] 时它后面前缀结束（`<`）的位置
    fn stripped_end(t: &[u8], i: usize) -> usize {
        t[i + 1..].iter().position(|&c| c == b'<').map_or(i + 1, |k| i + 1 + k)
    }

    /// 去掉打印器内部的标记：不计入统计的标记本身，与只计入统计的整段
    fn clean(t: &str) -> String {
        // 标记都是单字节（\u{1}..\u{4}），不会出现在多字节字符中间：按字节找标记，其间整段拷贝
        let mut out = String::with_capacity(t.len());
        let mut hidden = false;
        let mut from = 0;
        for (i, &c) in t.as_bytes().iter().enumerate() {
            if !(1..=4).contains(&c) && c != STRIPPED {
                continue;
            }
            if !hidden {
                out.push_str(&t[from..i]);
            }
            match c {
                3 => hidden = true,
                4 => hidden = false,
                _ => {}
            }
            from = if c == STRIPPED { Printer::stripped_end(t.as_bytes(), i) } else { i + 1 };
        }
        if !hidden {
            out.push_str(&t[from..]);
        }
        out
    }

    /// 同 [`Printer::clean`]，原地去掉（输出只会变短）
    fn clean_owned(t: String) -> String {
        let mut b = t.into_bytes();
        let (mut w, mut from, mut hidden) = (0, 0, false);
        for i in 0..b.len() {
            let c = b[i];
            if !(1..=4).contains(&c) && c != STRIPPED {
                continue;
            }
            if !hidden {
                b.copy_within(from..i, w);
                w += i - from;
            }
            match c {
                3 => hidden = true,
                4 => hidden = false,
                _ => {}
            }
            from = if c == STRIPPED { Printer::stripped_end(&b, i) } else { i + 1 };
        }
        if !hidden {
            let n = b.len() - from;
            b.copy_within(from.., w);
            w += n;
        }
        b.truncate(w);
        // 去掉的只是单字节的 ASCII 控制符与它们围起的整段，剩下的仍是合法 UTF-8
        String::from_utf8(b).expect("去掉标记后仍是 UTF-8")
    }

    /// `text[i..]` 处可取别名的片段（按方言给出的规则 `rules`）：（结束位置，基础名）
    fn aliased_at(rules: &[(&'static str, &'static str)], text: &str, i: usize) -> Option<(usize, &'static str)> {
        // 先查前一个字符（逐字节等价于原来的按字符判断：非 ASCII 字节不是字母数字），再按首字节筛规则：
        // 每个字节都要调一次，这两步挡掉绝大多数位置
        let bytes = text.as_bytes();
        if i > 0 && matches!(bytes[i - 1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'.' | b'$' | b'#') {
            return None;
        }
        let b0 = bytes[i];
        let rest = &text[i..];
        let (prefix, base) = rules.iter().find(|(p, _)| p.as_bytes().first() == Some(&b0) && rest.starts_with(p))?;
        if *prefix == "loc(" && !text[..i].trim_end().ends_with(['=', '[', ',']) {
            return None;
        }
        if !prefix.ends_with(['<', '(']) {
            // 无参数的形式（`#llvm.di_null_type`）：后面不能再接名字字符或 `<`
            let after = &rest[prefix.len()..];
            return (!after.starts_with(|c: char| c.is_ascii_alphanumeric() || "_.$<".contains(c))).then_some((i + prefix.len(), base));
        }
        let b = text.as_bytes();
        let (mut j, mut depth) = (i + prefix.len() - 1, 0i32);
        while j < b.len() {
            match b[j] {
                b'"' => {
                    j += 1;
                    while j < b.len() && b[j] != b'"' {
                        j += if b[j] == b'\\' { 2 } else { 1 };
                    }
                }
                b'-' if b.get(j + 1) == Some(&b'>') => j += 1,
                // 比较符（`affine_set` 里的 `>=`）不是括号
                b'>' | b'<' if b.get(j + 1) == Some(&b'=') => j += 1,
                b'<' | b'(' | b'[' | b'{' => depth += 1,
                b'>' | b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some((j + 1, base));
                    }
                }
                _ => {}
            }
            j += 1;
        }
        None
    }

    /// 文本中可取别名的片段（含嵌套的），按出现顺序：（起，止，基础名，是否计入统计）
    fn aliased_spans(rules: &[(&'static str, &'static str)], text: &str) -> Vec<(usize, usize, &'static str, bool)> {
        Printer::aliased_spans_in(rules, text, 0, text.len())
    }

    /// 同 [`Printer::aliased_spans`]，但只找从 `[from, to)` 中开始的片段（片段可以延伸到 `to` 之后）；`from` 须是行首或 0：
    /// 片段与标记、引号都不跨行，行首的扫描状态总是“在引号外、计入统计”
    fn aliased_spans_in(rules: &[(&'static str, &'static str)], text: &str, from: usize, to: usize) -> Vec<(usize, usize, &'static str, bool)> {
        let b = &text.as_bytes()[..to];
        // 各规则的首字节：其它字节处不可能开始一个片段，不必调 `aliased_at`
        let mut first = [false; 256];
        for (p, _) in rules {
            if let Some(&c) = p.as_bytes().first() {
                first[c as usize] = true;
            }
        }
        let (mut out, mut i, mut visited) = (Vec::new(), from, true);
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        i += if b[i] == b'\\' { 2 } else { 1 };
                    }
                    i += 1;
                    continue;
                }
                1 => visited = false,
                2..=4 => visited = true,
                c if !first[c as usize] => {}
                // 前一个字符是名字的一部分：不可能在这里开始一个片段（同 `aliased_at` 开头的判断，提前做，省掉调用）
                _ if i > 0 && matches!(b[i - 1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'.' | b'$' | b'#') => {}
                _ => {
                    if let Some((end, base)) = Printer::aliased_at(rules, text, i) {
                        out.push((i, end, base, visited));
                    }
                }
            }
            i += 1;
        }
        out
    }

    /// 同 [`Printer::aliased_spans`]；输出大且执行器多线程时在换行处切段并行扫描，再按顺序拼接
    fn aliased_spans_par(rules: &[(&'static str, &'static str)], text: &str, exec: &MultiThreadExecutor) -> Vec<(usize, usize, &'static str, bool)> {
        const MIN: usize = 1 << 20;
        let threads = exec.threads();
        if threads <= 1 || text.len() < MIN || rules.is_empty() {
            return Printer::aliased_spans(rules, text);
        }
        // 段的起点：大致等分后挪到下一个行首
        let n = threads * 4;
        let mut starts = vec![0usize];
        for k in 1..n {
            let at = text.len() * k / n;
            if let Some(nl) = text.as_bytes()[at..].iter().position(|&c| c == b'\n') {
                let s = at + nl + 1;
                if s > *starts.last().unwrap_or(&0) && s < text.len() {
                    starts.push(s);
                }
            }
        }
        let mut parts: Vec<Vec<(usize, usize, &'static str, bool)>> = starts.iter().map(|_| Vec::new()).collect();
        exec.scope(|s| {
            for (k, part) in parts.iter_mut().enumerate() {
                let (from, to) = (starts[k], starts.get(k + 1).copied().unwrap_or(text.len()));
                s.execute(move || *part = Printer::aliased_spans_in(rules, text, from, to), None);
            }
        });
        parts.concat()
    }

    /// 照 mlir-opt 重新取别名：统计可取别名的片段（不计标记区间内的），按（嵌套深度、基础名、首次出现）排序，
    /// 同名依次编号 `map`、`map1`、..；正文与定义中的片段换成别名，定义写在最前。
    ///
    /// 打印位置时（正文里有 [`LOC_START`]..[`LOC_END`] 标记的 op 位置），位置连同其中嵌套的位置也取别名（`#loc`、`#loc1`、..），
    /// 与属性别名一起排序；位置别名与只在位置里用到的属性别名推迟到末尾定义（同 mlir-opt 推迟打印的别名）。
    fn realias(rules: &[(&'static str, &'static str)], body: String, exec: &MultiThreadExecutor) -> String {
        let spans = Printer::aliased_spans_par(rules, &body, exec);
        let has_locs = body.contains(LOC_START);
        // 没有可取别名的片段、也没有内部标记时原样交回，免得把整个输出再复制一遍
        if spans.is_empty() && !has_locs && !body.as_bytes().iter().any(|&c| (1..=4).contains(&c) || c == STRIPPED) {
            return body;
        }
        let owned = body;
        let body = owned.as_str();
        // 去重：每段文字的首次（计入统计的）出现
        let mut order: Vec<(&str, &'static str, usize)> = Vec::new();
        let mut seen: IdSet<&str> = IdSet::default();
        for &(s, e, base, visited) in &spans {
            let t = &body[s..e];
            if visited && seen.insert(t) {
                order.push((t, base, s));
            }
        }
        if order.is_empty() && !has_locs {
            // 没有要取的别名：原地去掉标记，不复制整个输出
            return Printer::clean_owned(owned);
        }
        // 嵌套深度：里面有其它可取别名的片段时比它们深一层
        fn depth_of(rules: &[(&'static str, &'static str)], t: &str) -> usize {
            let inner = Printer::aliased_spans(rules, t);
            inner.iter().filter(|(s, e, ..)| !(*s == 0 && *e == t.len())).map(|(s, e, ..)| 1 + depth_of(rules, &t[*s..*e])).max().unwrap_or(0)
        }
        // 位置区间与其中的位置（连同嵌套的）
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        let mut locs = LocTable::default();
        let mut tops: Vec<usize> = Vec::new();
        // op 的起点标记与位置成对（嵌套的 op 用栈配对）：位置按所属 op 的起点排先后
        let mut opened: Vec<usize> = Vec::new();
        let mut from = 0;
        while let Some(i) = body[from..].find([OP_START, LOC_START]).map(|i| from + i) {
            if body[i..].starts_with(OP_START) {
                opened.push(i);
                from = i + OP_START.len_utf8();
                continue;
            }
            let start = i + LOC_START.len_utf8();
            let end = body[start..].find(LOC_END).map_or(body.len(), |j| start + j);
            ranges.push((i, end));
            let first = opened.pop().unwrap_or(i);
            tops.push(locs.intern(rules, &Location::parse(&body[start..end]), first, &depth_of));
            from = end;
        }
        // 每段文字是否每次出现都在位置区间里（位置区间按出现先后、互不重叠：二分查）
        let mut all_in_locs: IdMap<&str, bool> = IdMap::default();
        if !ranges.is_empty() {
            for &(s, e, ..) in &spans {
                let k = ranges.partition_point(|(a, _)| *a < s);
                let inside = k > 0 && s < ranges[k - 1].1;
                *all_in_locs.entry(&body[s..e]).or_insert(true) &= inside;
            }
        }
        let deferred = |t: &str| -> bool { !ranges.is_empty() && all_in_locs.get(t).copied().unwrap_or(true) };
        // 排序：属性片段与位置一起
        let mut ranked: Vec<(usize, &'static str, usize, Item<'_>)> = order.iter().map(|&(t, base, at)| (depth_of(rules, t), base, at, Item::Attr(t))).collect();
        ranked.extend(locs.entries.iter().enumerate().map(|(k, e)| (e.depth, "loc", e.first, Item::Loc(k))));
        ranked.sort_by(|x, y| (x.0, x.1, x.2).cmp(&(y.0, y.1, y.2)));
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let mut names: Vec<(&str, String)> = Vec::new();
        let mut loc_names: Vec<String> = vec![String::new(); locs.entries.len()];
        for (_, base, _, item) in &ranked {
            let n = counts.entry(base).or_insert(0);
            let name = if *n == 0 { format!("#{base}") } else { format!("#{base}{n}") };
            *n += 1;
            match item {
                Item::Attr(t) => names.push((t, name)),
                Item::Loc(k) => loc_names[*k] = name,
            }
        }
        // 片段文字 → 在 `names` 中的下标
        let index: IdMap<&str, usize> = names.iter().enumerate().map(|(k, (t, _))| (*t, k)).collect();
        // 片段 `x` 的别名：同按 `names` 的先后找第一个"原文或去掉标记后等于它"的（两种各查一次，取先的）
        let lookup = |x: &str| -> Option<&String> {
            let raw = index.get(x).copied();
            let cleaned = if x.as_bytes().iter().any(|&c| (1..=4).contains(&c) || c == STRIPPED) { index.get(Printer::clean(x).as_str()).copied() } else { None };
            let k = match (raw, cleaned) {
                (Some(a), Some(b)) => a.min(b),
                (a, b) => a.or(b)?,
            };
            Some(&names[k].1)
        };
        // 替换：最外层先匹配；整段 `skip` 处不换（定义自身）
        let replace = |text: &str, skip: bool| -> String {
            let mut out = String::new();
            let (b, mut i) = (text.as_bytes(), 0);
            while i < b.len() {
                if b[i] == b'"' {
                    let start = i;
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        i += if b[i] == b'\\' { 2 } else { 1 };
                    }
                    i = (i + 1).min(b.len());
                    out.push_str(&text[start..i]);
                    continue;
                }
                if b[i] == STRIPPED {
                    // 去前缀的属性：有别名就换成别名，否则只留 `<..>`（里面的片段照常替换）
                    match Printer::aliased_at(rules, text, i + 1).and_then(|(end, _)| Some((end, lookup(&text[i + 1..end])?))) {
                        Some((end, name)) => {
                            out.push_str(name);
                            i = end;
                        }
                        None => i = Printer::stripped_end(b, i),
                    }
                    continue;
                }
                if !(skip && i == 0)
                    && let Some((end, _)) = Printer::aliased_at(rules, text, i)
                    && let Some(name) = lookup(&text[i..end])
                {
                    out.push_str(name);
                    i = end;
                    continue;
                }
                let ch = text[i..].chars().next().unwrap_or(' ');
                out.push(ch);
                i += ch.len_utf8();
            }
            out
        };
        // 正文里的位置换成别名
        let text: alloc::borrow::Cow<'_, str> = if ranges.is_empty() {
            alloc::borrow::Cow::Borrowed(body)
        } else {
            let mut t = String::with_capacity(body.len());
            let mut last = 0;
            for ((a, b), k) in ranges.iter().zip(&tops) {
                t.push_str(&body[last..*a]);
                t.push_str(&loc_names[*k]);
                last = (*b + LOC_END.len_utf8()).min(body.len());
            }
            t.push_str(&body[last..]);
            t.retain(|c| c != OP_START);
            alloc::borrow::Cow::Owned(t)
        };
        let mut out = String::new();
        let mut tail = String::new();
        for (_, _, _, item) in &ranked {
            match item {
                Item::Attr(t) => {
                    let name = index.get(t).map_or("", |&k| names[k].1.as_str());
                    let target = if deferred(t) { &mut tail } else { &mut out };
                    let _ = writeln!(target, "{name} = {}", Printer::clean(&replace(t, true)));
                }
                Item::Loc(k) => {
                    let shown = locs.entries[*k].loc.with_children(&|c| Location::Other(loc_names[locs.find(c)].clone()));
                    let _ = writeln!(tail, "{} = loc({})", loc_names[*k], Printer::clean(&replace(&shown.to_string(), false)));
                }
            }
        }
        out.push_str(&Printer::clean(&replace(&text, false)));
        if !tail.is_empty() {
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&tail);
        }
        out
    }
}

/// 参与排序的别名：属性片段，或位置表里的一项
enum Item<'t> {
    Attr(&'t str),
    Loc(usize),
}

/// 打印中途收集的位置（连同嵌套的）：同样的位置（按文字）只记一次
#[derive(Default)]
struct LocTable {
    entries: Vec<LocEntry>,
    /// 文字 → 下标
    keys: IdMap<String, usize>,
}

struct LocEntry {
    loc: Location,
    /// 别名的嵌套深度（同属性片段：里面有取别名的东西时比它们深一层）
    depth: usize,
    /// 首次出现的位置（正文中的偏移），排序用
    first: usize,
}

impl LocTable {
    /// 登记 `loc` 与其中嵌套的位置（先登记里面的），返回下标
    fn intern(&mut self, rules: &[(&'static str, &'static str)], loc: &Location, first: usize, depth_of: &dyn Fn(&[(&'static str, &'static str)], &str) -> usize) -> usize {
        let key = loc.to_string();
        if let Some(&k) = self.keys.get(&key) {
            return k;
        }
        let mut depth = 0;
        for c in loc.children() {
            let k = self.intern(rules, c, first, depth_of);
            depth = depth.max(self.entries[k].depth + 1);
        }
        let attrs = match loc {
            Location::Fused { metadata: Some(m), .. } => Some(m.as_str()),
            Location::Other(t) => Some(t.as_str()),
            _ => None,
        };
        if let Some(t) = attrs {
            let whole = Printer::aliased_at(rules, t, 0).is_some_and(|(e, _)| e == t.len());
            depth = depth.max(depth_of(rules, t) + usize::from(whole));
        }
        self.keys.insert(key, self.entries.len());
        self.entries.push(LocEntry { loc: loc.clone(), depth, first });
        self.entries.len() - 1
    }

    /// 已登记的 `loc` 的下标
    fn find(&self, loc: &Location) -> usize {
        self.keys.get(&loc.to_string()).copied().unwrap_or(0)
    }
}

impl Printer<'_> {
    /// 十进制写 `n`（不经格式化机制）
    fn push_u32(out: &mut String, mut n: u32) {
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

/// op 的位置在打印中途的起止标记：打印完再换成别名（[`Printer::realias`]）
const LOC_START: char = '\u{5}';
const LOC_END: char = '\u{6}';
/// 打印位置时 op 的起点标记：位置别名按 op 的起点排先后（mlir-opt 先访问 op 自己的位置、再访问 region 里的）
const OP_START: char = '\u{7}';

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
    exec: &'p MultiThreadExecutor,
    /// 还可以分段并行：只在最外面一层并行，任务里的打印器为 `false`
    par: bool,
    /// 打印位置（[`PrintFlags::debuginfo`]）
    loc: Locs<'p>,
    /// region 只写 `{...}`（[`PrintFlags::skip_regions`]）
    skip_regions: bool,
}

/// 块里至少这么多 op 才分段并行打印
const PAR_MIN_OPS: usize = 64;

impl<'p> Printer<'p> {
    /// 去前缀打印方言属性（`full` 是完整形式 `#ns<..>`）：留给取别名时决定（见 [`STRIPPED`]）
    pub(crate) fn stripped(full: &str) -> String {
        format!("{}{full}", STRIPPED as char)
    }

    /// 省掉方言前缀的类型 `T`（MLIR 的 `printStrippedAttrOrType`）：`!llvm.ptr<3>` 写成 `<3>`；
    /// 去掉前缀后什么都不剩（或不是 `T`）时写完整类型
    pub fn type_stripped<T: TypeTrait>(ctx: &Context, t: Ty) -> String {
        let s = Printer::type_text(ctx, t);
        match s.find('<') {
            Some(i) if s[1..i].split_once('.') == Some((T::DIALECT, T::NAME)) => String::from(&s[i..]),
            _ => s,
        }
    }

    /// `4x?xf32`，[`Cursor::shape_and_elem`] 的逆
    pub(crate) fn shape_and_elem(ctx: &Context, shape: &[i64], elem: Ty) -> String {
        let mut out: String = shape.iter().map(|&d| if d == Shaped::DYNAMIC { String::from("?x") } else { format!("{d}x") }).collect();
        out.push_str(&Printer::type_text(ctx, elem));
        out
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
        format!("{}({} : {})", self.label(b), self.values(vs), Printer::types_text(ssa.ctx(), vs.iter().map(|v| ssa.value(*v).ty())))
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
        format!("{UNVISITED_START}{text}{UNVISITED_END}")
    }

    /// 同 [`attr_dict`](Self::attr_dict)，前面带 ` attributes`
    pub fn attributes(&self, ctx: &Context, attrs: &[(Sym, Attr)], elided: &[&str]) -> String {
        let d = self.attr_dict(ctx, attrs, elided);
        if d.is_empty() { d } else { format!(" attributes{d}") }
    }

    /// 换行、缩进一层后写 `(%a: t, ..) { .. }`：入口块参数写在 region 之前（如 linalg.map / reduce 的长形式）
    pub fn region_with_signature(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> String {
        let inner = Printer { names: self.names, local: self.local, dialects: self.dialects, indent: self.indent + 2, generic: self.generic, ns: self.ns, exec: self.exec, par: self.par, loc: self.loc, skip_regions: self.skip_regions };
        let args: Vec<String> = ssa.region(r).blocks().first().map(|b| ssa.block(*b).args().iter().map(|a| format!("{}: {}", self.value(*a), Printer::type_text(ctx, ssa.value(*a).ty()))).collect()).unwrap_or_default();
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
        let inner = Printer { names: self.names, local: self.local, dialects: self.dialects, indent: self.indent + 2, generic: self.generic, ns: self.ns, exec: self.exec, par: self.par, loc: self.loc, skip_regions: self.skip_regions };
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
                            format!("{}: {}{}", self.value(*a), Printer::type_text(ssa.ctx(), ssa.value(*a).ty()), self.arg_loc(ssa, *a))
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
        let threads = self.exec.threads();
        if !self.par || threads <= 1 || ssa.block(b).len() < PAR_MIN_OPS {
            for o in ssa.block(b).ops() {
                if Some(o) != skip {
                    self.op_into(ctx, ssa, o, out);
                }
            }
            return;
        }
        let ops: Vec<OpId> = ssa.block(b).ops().filter(|&o| Some(o) != skip).collect();
        let serial = Printer { par: false, ..*self };
        let serial = &serial;
        // 命名时推迟了这个块：每段先给自己的 op 的 region 命名（并在段内释放）
        let seed = self.names.deferred.get(&b);
        // 段数取线程数的若干倍，让各段耗时不均时也能摊平
        let chunk = ops.len().div_ceil(threads * 8).max(1);
        let mut parts: Vec<String> = ops.chunks(chunk).map(|_| String::new()).collect();
        self.exec.scope(|s| {
            for (os, part) in ops.chunks(chunk).zip(parts.iter_mut()) {
                s.execute(move || {
                    let local = seed.map(|seed| Names::local(serial.dialects, ssa, serial.generic, serial.names.nameloc, os, seed));
                    let p = Printer { local: local.as_ref().or(serial.local), ..*serial };
                    for &o in os {
                        p.op_into(ctx, ssa, o, part);
                    }
                }, None);
            }
        });
        out.reserve(parts.iter().map(String::len).sum());
        for part in parts {
            out.push_str(&part);
        }
    }

    /// 一个 op 的整行（含缩进与换行），直接写进 `out`
    fn op_into(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        self.pad(out, self.indent);
        if self.loc.on {
            out.push(OP_START);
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
            out.push(LOC_START);
            self.op_loc(ssa, op, out);
            out.push(LOC_END);
            out.push(')');
        }
        out.push('\n');
    }

    /// `op` 的位置：写了 `loc(..)` 的照写；读入的按源文件算 `"名字":行:列`；其余 `unknown`
    fn op_loc(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut String) {
        if let Some(l) = ssa.op(op).data().loc() {
            out.push_str(ssa.ctx().sym_str(l));
            return;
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
        format!(" loc({})", loc.map_or("unknown", |l| ssa.ctx().sym_str(l)))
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
            let inner = Printer { names: self.names, local: self.local, dialects: self.dialects, indent: self.indent, generic: false, ns: e.default_dialect, exec: self.exec, par: self.par, loc: self.loc, skip_regions: self.skip_regions };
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
            let _ = write!(out, " {UNVISITED_START}<{{");
            Printer::write_named(out, ctx, props.iter().copied());
            let _ = write!(out, "}}>{UNVISITED_END}");
        }
        if !o.regions().is_empty() {
            // 通用格式里的 op 不给 region 默认方言
            let inner = Printer { names: self.names, local: self.local, dialects: self.dialects, indent: self.indent, generic: self.generic, ns: "", exec: self.exec, par: self.par, loc: self.loc, skip_regions: self.skip_regions };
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
            let _ = write!(out, " {UNVISITED_START}{{");
            Printer::write_named(out, ctx, o.attr_list(ctx));
            let _ = write!(out, "}}{UNVISITED_END}");
        }
        let inputs: Vec<_> = o.operands().iter().map(|v| ssa.value(*v).ty()).collect();
        let results: Vec<_> = o.results().iter().map(|v| ssa.value(*v).ty()).collect();
        let _ = write!(out, " : {UNVISITED_START}{}{UNVISITED_END}", Printer::signature_text(ctx, &inputs, &results));
        let mut all: Vec<(&str, Attr)> = o.attr_list(ctx).collect();
        all.extend(props);
        all.sort_by(|a, b| a.0.cmp(b.0));
        let spaced = |ts: &[Ty]| ts.iter().map(|&t| Printer::type_text(ctx, t)).collect::<Vec<_>>().join(" ");
        let _ = write!(out, "{VISIT_ONLY_START}{} {}", spaced(&inputs), spaced(&results));
        for (_, v) in all {
            if v != Attr::UNIT {
                out.push_str(" = ");
                Printer::write_attr(out, ctx, v);
            }
        }
        out.push(VISIT_ONLY_END);
    }
}

//! 属性别名（`#map`、`#loc`、`#loop_annotation1`）：编号、次序、定义的位置同 mlir-opt。
//!
//! 写属性时，登记过别名的（[`Context::alias`]）不写正文，只留一个标记和它的编号；整篇打完后 [`Aliases`] 按标记取名、填回。
//! 不参与取别名的文字（[`Printer::attr_text`] 等）在出口把标记展开成正文。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use mlircontext::{Attr, AttrData, Context, IdMap};

use crate::{Cursor, Location, Printer};

/// 标记的开头：后接 [`Mark`] 的一个字母，属性标记再接 `编号;`。打印出的文字里不会有这个字符（字符串里的已转义）
const ESC: char = '\u{1}';

/// 打印中途留下的标记
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// 一个能取别名的属性
    Attr = b'a' as isize,
    /// 同上，去前缀打印的（`$scope` 只写 `<..>`）：取不到别名时只写 `<` 起的部分
    Stripped = b's' as isize,
    /// 到 [`Self::Seen`] 为止的属性不计入统计（在别处计入了的仍换成别名）
    Unseen = b'u' as isize,
    Seen = b'v' as isize,
    /// 到 [`Self::Show`] 为止只计入统计，不出现在输出里
    Hide = b'h' as isize,
    Show = b'i' as isize,
    /// op 的开头：位置别名按它排先后（mlir-opt 先访问 op 自己的位置、再访问 region 里的）
    Op = b'o' as isize,
    /// op 的位置，到 [`Self::LocEnd`] 为止
    Loc = b'l' as isize,
    LocEnd = b'm' as isize,
}

impl Mark {
    pub(crate) fn put(self, out: &mut String) {
        out.push(ESC);
        out.push(self as u8 as char);
    }

    pub(crate) fn put_attr(self, out: &mut String, a: Attr) {
        self.put(out);
        Printer::push_u32(out, a.index());
        out.push(';');
    }

    /// `text` 以属性标记开头时，改成 [`Self::Stripped`]
    pub(crate) fn stripped(text: &str) -> Option<String> {
        let rest = text.strip_prefix(ESC)?.strip_prefix(Mark::Attr as u8 as char)?;
        let mut out = String::new();
        Mark::Stripped.put(&mut out);
        Some(out + rest)
    }

    /// `text` 从 `from` 起的下一个标记：起点、终点、种类、属性（只有属性标记有，其余为 [`Attr::UNIT`]）
    fn next(text: &str, from: usize) -> Option<(usize, usize, Mark, Attr)> {
        let at = from + text[from..].find(ESC)?;
        let rest = &text[at + 2..];
        let mark = match text.as_bytes()[at + 1] {
            c @ (b'a' | b's') => {
                let n = rest.find(';')?;
                return Some((at, at + 3 + n, if c == b'a' { Mark::Attr } else { Mark::Stripped }, Attr::at(rest[..n].parse().ok()?)));
            }
            b'u' => Mark::Unseen,
            b'v' => Mark::Seen,
            b'h' => Mark::Hide,
            b'i' => Mark::Show,
            b'o' => Mark::Op,
            b'l' => Mark::Loc,
            _ => Mark::LocEnd,
        };
        Some((at, at + 2, mark, Attr::UNIT))
    }

    /// `text` 里的属性标记
    fn attrs(text: &str) -> impl Iterator<Item = Attr> {
        let mut from = 0;
        core::iter::from_fn(move || {
            let (_, end, mark, a) = Mark::next(text, from)?;
            from = end;
            Some((mark, a))
        })
        .filter_map(|(m, a)| matches!(m, Mark::Attr | Mark::Stripped).then_some(a))
    }
}

impl Printer<'_> {
    /// 按原文存着的文字（没登记写法的方言属性、位置）：里面能取别名的属性换成标记
    pub(crate) fn write_raw(out: &mut String, ctx: &Context, text: &str) {
        let b = text.as_bytes();
        let (mut from, mut i) = (0, 0);
        while i < b.len() {
            if b[i] == b'"' {
                i += Cursor::string_len(&text[i..]).unwrap_or(b.len() - i);
                continue;
            }
            let word = i + usize::from(b[i] == b'#');
            let end = word + b[word..].iter().take_while(|c| Cursor::is_suffix(**c)).count();
            // 单说一个 `loc(..)` 的只有作参数值、列表元素时才是属性
            let loc_value = || text[..i].trim_end().ends_with(['=', '[', ',']);
            let name = &text[word..end];
            let found = !name.is_empty() && (word > i || matches!(b.get(end), Some(b'<' | b'('))) && ctx.alias(ctx.sym(name)).is_some() && (name != "loc" || loc_value());
            match found.then(|| Cursor::attr_prefix(ctx, &text[i..])).flatten() {
                Some((a, n)) => {
                    out.push_str(&text[from..i]);
                    Printer::write_untyped(out, ctx, a);
                    i += n;
                    from = i;
                }
                None => i = end.max(i + 1),
            }
        }
        out.push_str(&text[from..]);
    }

    /// 标记全部展开成正文
    pub(crate) fn plain(ctx: &Context, text: String) -> String {
        if !text.contains(ESC) {
            return text;
        }
        let mut out = String::with_capacity(text.len());
        Aliases::new(ctx, false).render(&text, &mut out);
        out
    }
}

/// 一个能取别名的属性
struct Entry<'c> {
    /// 正文，嵌套的属性是标记
    text: String,
    base: &'c str,
    /// 嵌套深度：里面有能取别名的属性时比它们深一层
    depth: usize,
    /// 首次计入统计的位置：（正文中的偏移，访问次序）
    first: Option<(usize, usize)>,
    /// 在 op 的位置之外出现过：定义写在最前；否则同位置别名一起推迟到末尾
    outside: bool,
    /// 取到的别名；空串为没有
    name: String,
}

/// 一个 op 位置（连同嵌套的，按文字去重）
struct LocEntry {
    loc: Location,
    depth: usize,
    first: usize,
    name: String,
}

/// 一次打印的全部别名
pub(crate) struct Aliases<'c> {
    ctx: &'c Context,
    /// 给属性取别名；否则都展开成正文
    on: bool,
    entries: IdMap<Attr, Entry<'c>>,
    visits: usize,
    locs: Vec<LocEntry>,
    /// 位置的文字 → `locs` 的下标
    loc_keys: IdMap<String, usize>,
    /// 正文里每个位置标记的偏移与它在 `locs` 的下标
    loc_at: Vec<(usize, usize)>,
}

impl<'c> Aliases<'c> {
    pub(crate) fn new(ctx: &'c Context, on: bool) -> Self {
        Self { ctx, on, entries: IdMap::default(), visits: 0, locs: Vec::new(), loc_keys: IdMap::default(), loc_at: Vec::new() }
    }

    /// 整篇 `body` 取别名：定义写在最前，只在位置里用到的与位置自己的写在末尾
    pub(crate) fn resolve(mut self, body: String) -> String {
        if !body.contains(ESC) {
            return body;
        }
        self.collect(&body);
        let (head, tail) = self.define();
        let mut out = head;
        out.reserve(body.len() + tail.len());
        self.render(&body, &mut out);
        if !tail.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out + &tail
    }

    /// 统计正文里的属性与位置
    fn collect(&mut self, body: &str) {
        let (mut from, mut seen, mut outside) = (0, true, true);
        // 嵌套的 op 用栈配对它的位置
        let mut opened: Vec<usize> = Vec::new();
        while let Some((at, end, mark, a)) = Mark::next(body, from) {
            from = end;
            match mark {
                Mark::Attr | Mark::Stripped if self.on => self.visit(a, seen.then_some(at), outside),
                Mark::Unseen => seen = false,
                Mark::Seen => seen = true,
                Mark::Op => opened.push(at),
                Mark::Loc => {
                    outside = false;
                    let first = opened.pop().unwrap_or(at);
                    let k = self.intern(&Location::parse(&body[end..Aliases::until(body, end, Mark::LocEnd).0]), first);
                    self.loc_at.push((at, k));
                }
                Mark::LocEnd => outside = true,
                _ => {}
            }
        }
    }

    /// `text` 从 `from` 起第一个 `mark` 的起点与终点；没有时都是末尾
    fn until(text: &str, mut from: usize, mark: Mark) -> (usize, usize) {
        while let Some((at, end, m, _)) = Mark::next(text, from) {
            if m == mark {
                return (at, end);
            }
            from = end;
        }
        (text.len(), text.len())
    }

    fn entry(&mut self, a: Attr) -> &mut Entry<'c> {
        if !self.entries.contains_key(&a) {
            let mut text = String::new();
            Printer::write_body(&mut text, self.ctx, a);
            let depth = self.depth(&text);
            let base = match self.ctx.attr_data(a) {
                AttrData::Builtin { name, .. } | AttrData::Extended { name, .. } => self.ctx.alias(*name).unwrap_or_default(),
                _ => "",
            };
            self.entries.insert(a, Entry { text, base, depth, first: None, outside: false, name: String::new() });
        }
        self.entries.get_mut(&a).expect("刚登记")
    }

    /// 含有文字 `text` 的东西的嵌套深度
    fn depth(&mut self, text: &str) -> usize {
        if self.on { Mark::attrs(text).map(|a| self.entry(a).depth + 1).max().unwrap_or(0) } else { 0 }
    }

    /// 属性 `a` 与里面嵌套的出现了一次；`at` 为 `None` 时不计入统计
    fn visit(&mut self, a: Attr, at: Option<usize>, outside: bool) {
        let n = self.visits;
        let e = self.entry(a);
        let first = e.first.or(at.map(|at| (at, n)));
        if first == e.first && (e.outside || !outside) {
            return;
        }
        (e.first, e.outside) = (first, e.outside || outside);
        let inner: Vec<Attr> = Mark::attrs(&e.text).collect();
        self.visits += 1;
        for x in inner {
            self.visit(x, at, outside);
        }
    }

    /// 登记位置 `loc` 与其中嵌套的（先登记里面的），返回下标
    fn intern(&mut self, loc: &Location, first: usize) -> usize {
        let key = format!("{loc}");
        if let Some(&k) = self.loc_keys.get(&key) {
            return k;
        }
        let mut depth = match loc {
            Location::Fused { metadata: Some(t), .. } | Location::Other(t) => self.depth(t),
            _ => 0,
        };
        for c in loc.children() {
            let k = self.intern(c, first);
            depth = depth.max(self.locs[k].depth + 1);
        }
        self.loc_keys.insert(key, self.locs.len());
        self.locs.push(LocEntry { loc: loc.clone(), depth, first, name: String::new() });
        self.locs.len() - 1
    }

    /// 按（嵌套深度、基础名、首次出现）取名，同名的依次编号；返回写在最前与末尾的定义
    fn define(&mut self) -> (String, String) {
        type Rank<'c> = (usize, &'c str, (usize, usize));
        let mut ranked: Vec<(Rank<'_>, Result<Attr, usize>)> = self.entries.iter().filter_map(|(&a, e)| Some(((e.depth, e.base, e.first?), Ok(a)))).collect();
        ranked.extend(self.locs.iter().enumerate().map(|(k, l)| ((l.depth, "loc", (l.first, k)), Err(k))));
        ranked.sort_by_key(|x| x.0);
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let (mut head, mut tail) = (String::new(), String::new());
        // 里面的比外面的浅，先取名：写定义时嵌套的都已有名字
        for ((_, base, _), item) in ranked {
            let n = counts.entry(base).or_insert(0);
            let name = if *n == 0 { format!("#{base}") } else { format!("#{base}{n}") };
            *n += 1;
            match item {
                Ok(a) => {
                    let e = &self.entries[&a];
                    let out = if e.outside { &mut head } else { &mut tail };
                    let _ = write!(out, "{name} = ");
                    self.render(&e.text, out);
                    out.push('\n');
                    self.entry(a).name = name;
                }
                Err(k) => {
                    let shown = self.locs[k].loc.with_children(&|c| Location::Other(self.loc_keys.get(&format!("{c}")).map_or_else(String::new, |&i| self.locs[i].name.clone())));
                    let _ = write!(tail, "{name} = loc(");
                    self.render(&format!("{shown}"), &mut tail);
                    tail.push_str(")\n");
                    self.locs[k].name = name;
                }
            }
        }
        (head, tail)
    }

    /// `text` 写进 `out`：有别名的写别名，没有的写正文，其余标记去掉
    fn render(&self, text: &str, out: &mut String) {
        let mut from = 0;
        while let Some((at, end, mark, a)) = Mark::next(text, from) {
            out.push_str(&text[from..at]);
            from = end;
            match mark {
                Mark::Hide => from = Aliases::until(text, end, Mark::Show).1,
                Mark::Loc => {
                    from = Aliases::until(text, end, Mark::LocEnd).1;
                    if let Ok(k) = self.loc_at.binary_search_by_key(&at, |x| x.0) {
                        out.push_str(&self.locs[self.loc_at[k].1].name);
                    }
                }
                Mark::Attr | Mark::Stripped => match self.entries.get(&a) {
                    Some(e) if !e.name.is_empty() => out.push_str(&e.name),
                    _ => {
                        let mut body = String::new();
                        Printer::write_body(&mut body, self.ctx, a);
                        let skip = if mark == Mark::Stripped { body.find('<').unwrap_or(0) } else { 0 };
                        self.render(&body[skip..], out);
                    }
                },
                _ => {}
            }
        }
        out.push_str(&text[from..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dialects, dialect};

    fn ctx() -> Context {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        ctx
    }

    /// 取别名：里面的先编号，重复的只定义一次；不登记别名的照写
    #[test]
    fn nested_and_repeated() {
        let ctx = ctx();
        let file = "#llvm.di_file<\"a\" in \"b\">";
        let text = format!("#llvm.di_module<file = {file}, name = \"#llvm.di_file<x>\">");
        let a = Cursor::parse_attr(&ctx, &text).unwrap();
        let body = format!("x {0} y {0} {1}", Printer::attr(&ctx, a), Printer::attr(&ctx, Cursor::parse_attr(&ctx, "#llvm.cconv<ccc>").unwrap()));
        assert_eq!(
            Aliases::new(&ctx, true).resolve(body.clone()),
            "#di_file = #llvm.di_file<\"a\" in \"b\">\n#di_module = #llvm.di_module<file = #di_file, name = \"#llvm.di_file<x>\">\nx #di_module y #di_module #llvm.cconv<ccc>"
        );
        assert_eq!(Aliases::new(&ctx, false).resolve(body), format!("x {text} y {text} #llvm.cconv<ccc>"));
        assert_eq!(Printer::attr_text(&ctx, a), text);
    }

    /// 不计入统计的：只在那里出现时写正文，别处也出现时才换；只计入统计的不出现在输出里
    #[test]
    fn unseen_and_hidden() {
        let ctx = ctx();
        let map = Printer::attr(&ctx, Cursor::parse_attr(&ctx, "affine_map<(d0) -> (d0)>").unwrap());
        let wrap = |open: Mark, close: Mark| {
            let mut out = String::new();
            open.put(&mut out);
            out.push_str(&map);
            close.put(&mut out);
            out
        };
        let resolve = |body: String| Aliases::new(&ctx, true).resolve(body);
        let unseen = wrap(Mark::Unseen, Mark::Seen);
        assert_eq!(resolve(format!("f({unseen})")), "f(affine_map<(d0) -> (d0)>)");
        assert_eq!(resolve(format!("f({unseen}, {map})")), "#map = affine_map<(d0) -> (d0)>\nf(#map, #map)");
        assert_eq!(resolve(format!("f({unseen}){}", wrap(Mark::Hide, Mark::Show))), "#map = affine_map<(d0) -> (d0)>\nf(#map)");
    }

    /// 原文里的：引号内、名字的一部分、不作参数值的 `loc(..)` 都不算
    #[test]
    fn raw_text() {
        let ctx = ctx();
        let raw = |t: &str| {
            let mut out = String::new();
            Printer::write_raw(&mut out, &ctx, t);
            assert_eq!(Printer::plain(&ctx, out.clone()), t);
            Mark::attrs(&out).count()
        };
        assert_eq!(raw("<a = affine_map<(d0) -> (d0)>, b = #llvm.di_null_type>"), 2);
        assert_eq!(raw("<l = loc(\"x\":1:2)>"), 1);
        for t in ["<\"affine_map<() -> ()>\">", "<my_affine_map<3>>", "<x loc(\"x\":1:2)>", "<#llvm.other<1>>", "<affine_map>", ""] {
            assert_eq!(raw(t), 0, "{t}");
        }
    }
}

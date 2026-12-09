//! 按链接脚本排的映像（[`Session::layout_script`]），语义同 lld：
//!
//! 1. 输入节归入脚本里第一个点中它的输出节（文件模式对文件名或其末段、节模式对节名做通配）；`/DISCARD/` 点中的丢掉。
//!    没点中的（孤儿）按名字归并（有 `SECTIONS` 时不改名），与脚本里同名的输出节也算；COMMON 符号归 `*(COMMON)`，没有就进
//!    `.bss`。脚本里没放进任何东西的输出节：只有 `PROVIDE` 的丢掉，否则继承前一个非空节的可写与否。
//! 2. 孤儿同 lld 的 `findOrphanPos` 插位：按 `getSectionRank` 找最相近的输出节，放在它后面（或前面）。
//! 3. 按命令序列走一遍 `.` 定地址（输出节与赋值交错）；文件偏移与地址对页大小同余。
//! 4. `PT_LOAD`：按地址顺序，权限一变、或不占文件字节的节后面又有占的、或地址往回走就另起一段；0 字节的节不起段。
//!    文件头与程序头不进任何段。
//!
//! 不支持：`MEMORY` 区域、按 `AT` 分开装载地址（只算 `LOADADDR`）、脚本表达式引用输入文件里的符号。

use std::collections::{HashMap, HashSet};

use super::super::script::{Assign, Cmd, Item, LExpr, Of, OutSec as ScriptSec, Script, glob};
use super::{Bounds, Def, Image, OutSec, Placer, SHF_EXECINSTR, SHF_WRITE, SHT_PROGBITS, Seg, Session, out_name};
use crate::TargetError;
use crate::elf::{SHF_ALLOC, SHF_TLS, SHT_NOBITS};

const SHT_NOTE: u32 = 7;
const SHT_INIT_ARRAY: u32 = 14;
const SHT_FINI_ARRAY: u32 = 15;
const SHT_PREINIT_ARRAY: u32 = 16;

/// 输出节里的一项
#[derive(Clone)]
enum Piece {
    /// 第 `file` 个文件的第 `sec` 节
    Input(usize, usize),
    /// COMMON 符号
    Common(String),
    Assign(Assign),
    /// `BYTE` / `SHORT` / `LONG` / `QUAD`
    Data(u8, LExpr),
}

/// 命令序列里的一项
#[derive(Clone)]
enum Slot {
    Assign(Assign),
    Out(usize),
}

/// 一个输出节在脚本布局里的附加信息
struct Extra {
    pieces: Vec<Piece>,
    script: Option<ScriptSec>,
    /// lld 的 sortRank
    rank: u32,
    /// 有输入节放进来
    inputs: bool,
    lma: u64,
}

/// 布局过程中的状态
struct Lay<'s, 'l> {
    s: &'s Session<'l>,
    outs: Vec<OutSec>,
    extra: Vec<Extra>,
    slots: Vec<Slot>,
}

impl Session<'_> {
    /// 按链接脚本 `script` 定地址
    pub(super) fn layout_script(&self, script: &Script) -> Result<Image, TargetError> {
        let mut l = Lay { s: self, outs: Vec::new(), extra: Vec::new(), slots: Vec::new() };
        let has_sections = script.cmds.iter().any(|c| matches!(c, Cmd::Section(_)));
        let mut taken: HashSet<(usize, usize)> = HashSet::new();
        let mut commons_taken = false;
        // 脚本里的输出节
        for cmd in &script.cmds {
            let sec = match cmd {
                Cmd::Assign(a) => {
                    l.slots.push(Slot::Assign(a.clone()));
                    continue;
                }
                Cmd::Section(sec) => sec,
            };
            let discard = sec.name == "/DISCARD/";
            let mut pieces = Vec::new();
            for item in &sec.items {
                match item {
                    Item::Input(desc) => {
                        if !commons_taken && desc.sections.iter().any(|p| glob(p, "COMMON")) {
                            commons_taken = true;
                            if !discard {
                                pieces.extend(self.common_names().into_iter().map(Piece::Common));
                            }
                        }
                        for (fi, f) in self.files.iter().enumerate() {
                            let full = f.name();
                            let base = full.rsplit('/').next().unwrap_or(full);
                            if !glob(&desc.file, base) && !glob(&desc.file, full) {
                                continue;
                            }
                            for (si, s) in f.sections().iter().enumerate() {
                                if !self.loadable(fi, si) || taken.contains(&(fi, si)) || !desc.sections.iter().any(|p| glob(p, &s.name)) {
                                    continue;
                                }
                                taken.insert((fi, si));
                                if !discard {
                                    pieces.push(Piece::Input(fi, si));
                                }
                            }
                        }
                    }
                    Item::Assign(a) => pieces.push(Piece::Assign(a.clone())),
                    Item::Data(n, e) => pieces.push(Piece::Data(*n, e.clone())),
                }
            }
            if !discard {
                let o = l.new_out(&sec.name, Some(sec.clone()));
                l.extra[o].pieces = pieces;
                l.slots.push(Slot::Out(o));
            }
        }
        // 孤儿；`.eh_frame` 同 lld 的合成节排在别的输入节之后
        let first_orphan = l.outs.len();
        let inputs = self.files.iter().enumerate().flat_map(|(fi, f)| f.sections().iter().enumerate().map(move |(si, s)| (fi, si, s)));
        let (eh, rest): (Vec<_>, Vec<_>) = inputs.partition(|(_, _, s)| s.name == ".eh_frame");
        for (fi, si, s) in rest.into_iter().chain(eh) {
            if !self.loadable(fi, si) || taken.contains(&(fi, si)) {
                continue;
            }
            let name = if has_sections { s.name.as_str() } else { out_name(&s.name) };
            let o = l.out_named(name);
            l.extra[o].pieces.push(Piece::Input(fi, si));
        }
        if !commons_taken {
            let names = self.common_names();
            if !names.is_empty() {
                let o = l.out_named(".bss");
                l.extra[o].pieces.extend(names.into_iter().map(Piece::Common));
            }
        }
        l.attributes(first_orphan);
        // GOT：大小先定好，放在孤儿里
        let mut got = None;
        {
            let place: HashMap<(usize, usize), (usize, u64)> = l.extra.iter().enumerate().flat_map(|(o, e)| e.pieces.iter().filter_map(move |p| if let Piece::Input(fi, si) = p { Some(((*fi, *si), (o, 0))) } else { None })).collect();
            let slots = self.got_slots(&place)?;
            if !slots.is_empty() || self.refs.contains_key("_GLOBAL_OFFSET_TABLE_") {
                let word = if self.arch.class64() { 8 } else { 4 };
                let o = l.out_named(".got");
                l.outs[o].kind = SHT_PROGBITS;
                l.outs[o].flags = SHF_ALLOC | SHF_WRITE;
                l.outs[o].nobits = false;
                l.outs[o].align = word;
                l.outs[o].size = (slots.len() as u64 + 1) * word;
                l.extra[o].inputs = true;
                l.extra[o].rank = rank(&l.outs[o]);
                got = Some((o, slots));
            }
        }
        l.insert_orphans(first_orphan);
        // 定地址
        let mut place = HashMap::new();
        let mut commons = HashMap::new();
        let mut fills = Vec::new();
        let mut placer = Placer::default();
        let script_syms = l.addresses(&mut place, &mut commons, &mut fills, &mut placer)?;
        let (segments, headers) = l.segments()?;
        let alloc: Vec<&OutSec> = l.outs.iter().filter(|o| o.flags & SHF_ALLOC != 0).collect();
        let lo = alloc.iter().map(|o| o.addr).min().unwrap_or(0);
        let end_of = |o: &&OutSec| o.addr + o.size;
        let text_end = alloc.iter().filter(|o| o.flags & SHF_EXECINSTR != 0).map(end_of).max().unwrap_or(lo);
        let rw_start = alloc.iter().filter(|o| o.flags & SHF_WRITE != 0).map(|o| o.addr).min().unwrap_or(lo);
        let data_end = alloc.iter().filter(|o| !o.nobits).map(end_of).max().unwrap_or(lo);
        let end = alloc.iter().map(end_of).max().unwrap_or(lo);
        let bounds = Bounds { base: lo, rw_start, text_end, data_end, end };
        fills.extend(placer.patches);
        let img = Image { outs: l.outs, place, symbols: HashMap::new(), symbol_info: HashMap::new(), got, segments, headers, fills, merged: placer.merged };
        self.finish(img, &commons, &bounds, script_syms)
    }

    /// 第 `fi` 个文件的第 `si` 节要不要放进映像（`SHF_ALLOC`、没被 COMDAT 丢掉）
    fn loadable(&self, fi: usize, si: usize) -> bool {
        let s = &self.files[fi].sections()[si];
        s.flags & SHF_ALLOC != 0 && !self.discarded.contains(&(fi, si))
    }

    /// COMMON 符号的名字（排好序）
    fn common_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.globals.iter().filter(|(_, d)| matches!(d, Def::Common { .. })).map(|(n, _)| n.clone()).collect();
        v.sort();
        v
    }
}

impl Lay<'_, '_> {
    fn new_out(&mut self, name: &str, script: Option<ScriptSec>) -> usize {
        self.outs.push(OutSec::new(name, SHT_NOBITS, 0));
        self.extra.push(Extra { pieces: Vec::new(), script, rank: 0, inputs: false, lma: 0 });
        self.outs.len() - 1
    }

    /// 名叫 `name` 的输出节（脚本里的也算），没有就新建一个孤儿
    fn out_named(&mut self, name: &str) -> usize {
        match self.outs.iter().position(|o| o.name == name) {
            Some(o) => o,
            None => self.new_out(name, None),
        }
    }

    /// 各输出节的类型、标志、对齐取自输入节；脚本里的空节：只有 `PROVIDE` 的丢掉，其余继承前一个非空节的 ALLOC | WRITE
    /// （同 lld 的 `adjustOutputSections`）
    fn attributes(&mut self, first_orphan: usize) {
        let s = self.s;
        let mut inherited = SHF_ALLOC;
        let order: Vec<usize> = self.slots.iter().filter_map(|x| if let Slot::Out(i) = x { Some(*i) } else { None }).chain(first_orphan..self.outs.len()).collect();
        let mut dropped = Vec::new();
        for o in order {
            let (mut kind, mut flags, mut align, mut inputs) = (SHT_NOBITS, 0u64, 1u64, false);
            for p in &self.extra[o].pieces {
                match p {
                    Piece::Input(fi, si) => {
                        let sec = &s.files[*fi].sections()[*si];
                        inputs = true;
                        flags |= sec.flags & (SHF_ALLOC | SHF_WRITE | SHF_EXECINSTR | SHF_TLS);
                        align = align.max(sec.align.max(1));
                        if sec.kind != SHT_NOBITS && (kind == SHT_NOBITS || sec.kind != SHT_PROGBITS) {
                            kind = sec.kind;
                        }
                    }
                    Piece::Common(n) => {
                        inputs = true;
                        flags |= SHF_ALLOC | SHF_WRITE;
                        if let Some(Def::Common { align: a, .. }) = s.globals.get(n) {
                            align = align.max(*a);
                        }
                    }
                    Piece::Data(..) => kind = SHT_PROGBITS,
                    Piece::Assign(_) => {}
                }
            }
            if inputs {
                inherited = flags;
            } else {
                if self.extra[o].pieces.iter().all(|p| matches!(p, Piece::Assign(a) if a.provide)) {
                    dropped.push(o);
                    continue;
                }
                flags = inherited & (SHF_ALLOC | SHF_WRITE);
                kind = SHT_PROGBITS;
            }
            if self.extra[o].script.as_ref().is_some_and(|x| x.noload) {
                kind = SHT_NOBITS;
            }
            let out = &mut self.outs[o];
            out.kind = kind;
            out.flags = flags;
            out.align = align;
            out.nobits = kind == SHT_NOBITS;
            self.extra[o].inputs = inputs;
            self.extra[o].rank = rank(out);
        }
        self.slots.retain(|x| !matches!(x, Slot::Out(i) if dropped.contains(i)));
    }

    /// 孤儿（下标 ≥ `first_orphan` 的输出节）插进命令序列：先按 rank 稳定排序，同 rank 的一组一起插
    fn insert_orphans(&mut self, first_orphan: usize) {
        let mut orphans: Vec<usize> = (first_orphan..self.outs.len()).filter(|&o| !self.extra[o].pieces.is_empty() || self.extra[o].inputs).collect();
        orphans.sort_by_key(|&o| self.extra[o].rank);
        // 跳过开头那条 `. = 地址`（lld 的特例）
        let begin = usize::from(matches!(self.slots.first(), Some(Slot::Assign(a)) if a.name == "."));
        let mut k = 0;
        while k < orphans.len() {
            let r = self.extra[orphans[k]].rank;
            let group: Vec<usize> = orphans[k..].iter().copied().take_while(|&o| self.extra[o].rank == r).collect();
            let pos = self.orphan_pos(begin, group[0]);
            k += group.len();
            for (n, g) in group.into_iter().enumerate() {
                self.slots.insert(pos + n, Slot::Out(g));
            }
        }
    }

    /// lld 的 `findOrphanPos`：找 rank 最接近（异或后前导零最多）的锚，rank 不小于锚就往后挪过同样接近的，否则放在锚前
    fn orphan_pos(&self, begin: usize, orphan: usize) -> usize {
        let rank_o = self.extra[orphan].rank;
        let e = self.slots.len();
        if self.outs[orphan].flags & SHF_ALLOC == 0 {
            return e;
        }
        let has_inputs = |x: &Slot| matches!(x, Slot::Out(j) if self.extra[*j].inputs);
        let proximity = |x: &Slot| -> i32 {
            match x {
                Slot::Out(j) if self.extra[*j].inputs => (rank_o ^ self.extra[*j].rank).leading_zeros() as i32,
                _ => -1,
            }
        };
        let (mut max, mut i) = (0, e);
        for j in begin..e {
            let Slot::Out(jo) = self.slots[j] else { continue };
            let p = proximity(&self.slots[j]);
            if p > max || (p == max && p >= 0 && self.extra[jo].rank <= rank_o) {
                max = p;
                i = j;
            }
        }
        if i == e {
            return e;
        }
        let Slot::Out(anchor) = self.slots[i] else { return e };
        if self.extra[anchor].rank <= rank_o {
            i += 1;
            let mut j = i;
            while j < e {
                if has_inputs(&self.slots[j]) {
                    if proximity(&self.slots[j]) != max {
                        break;
                    }
                    i = j + 1;
                }
                j += 1;
            }
        } else {
            while i > begin && !has_inputs(&self.slots[i - 1]) {
                i -= 1;
            }
        }
        if !self.slots[i..].iter().any(has_inputs) {
            return e;
        }
        while i < e && matches!(&self.slots[i], Slot::Assign(a) if a.name != ".") {
            i += 1;
        }
        i
    }

    /// 按命令序列走一遍 `.`：各输出节的地址与大小、输入节与 COMMON 的位置、数据项；返回脚本赋值定义的符号
    fn addresses(&mut self, place: &mut HashMap<(usize, usize), (usize, u64)>, commons: &mut HashMap<String, (usize, u64)>, fills: &mut Vec<(usize, u64, Vec<u8>)>, placer: &mut Placer) -> Result<HashMap<String, u64>, TargetError> {
        let s = self.s;
        let mut dot = 0u64;
        let mut syms: HashMap<String, u64> = HashMap::new();
        let mut lma_offset = 0i64;
        let mut datas = Vec::new();
        for slot in self.slots.clone() {
            let o = match slot {
                Slot::Assign(a) => {
                    self.assign(&a, &mut dot, &mut syms, false)?;
                    continue;
                }
                Slot::Out(o) => o,
            };
            let sec = self.extra[o].script.clone();
            let alloc = self.outs[o].flags & SHF_ALLOC != 0;
            let mut align = self.outs[o].align;
            if let Some(a) = sec.as_ref().and_then(|x| x.align.as_ref()) {
                align = align.max(self.eval(a, dot, &syms)?);
            }
            let start = match sec.as_ref().and_then(|x| x.addr.as_ref()) {
                Some(e) => self.eval(e, dot, &syms)?,
                None => dot.next_multiple_of(align.max(1)),
            };
            if let Some(e) = sec.as_ref().and_then(|x| x.lma.as_ref()) {
                lma_offset = self.eval(e, start, &syms)? as i64 - start as i64;
            }
            let mut here = start;
            for p in self.extra[o].pieces.clone() {
                match p {
                    Piece::Input(fi, si) => s.put(o, fi, si, &mut here, start, placer, place),
                    Piece::Common(n) => {
                        let Some(&Def::Common { size, align }) = s.globals.get(&n) else { continue };
                        here = here.next_multiple_of(align.max(1));
                        commons.insert(n, (o, here - start));
                        here += size;
                    }
                    Piece::Assign(a) => self.assign(&a, &mut here, &mut syms, true)?,
                    Piece::Data(n, e) => {
                        datas.push((o, here - start, n, e, here));
                        here += u64::from(n);
                    }
                }
            }
            let out = &mut self.outs[o];
            out.align = align;
            out.addr = start;
            out.size = here - start;
            self.extra[o].lma = start.wrapping_add_signed(lma_offset);
            if alloc {
                dot = here;
            }
        }
        // 数据项的值要等地址都定了才算
        for (o, at, n, e, here) in datas {
            let v = self.eval(&e, here, &syms)?;
            fills.push((o, at, v.to_le_bytes()[..usize::from(n)].to_vec()));
        }
        Ok(syms)
    }

    /// 执行一条赋值；`in_section`：在输出节里（`.` 只能往前走）
    fn assign(&self, a: &Assign, dot: &mut u64, syms: &mut HashMap<String, u64>, in_section: bool) -> Result<(), TargetError> {
        let v = self.eval(&a.value, *dot, syms)?;
        let cur = if a.name == "." { *dot } else { syms.get(&a.name).copied().unwrap_or(0) };
        let v = match a.op.compound() {
            None => v,
            Some(op) => op.apply(cur, v)?,
        };
        if a.name == "." {
            if in_section && v < *dot {
                return Err(TargetError::new(format!("链接脚本：`.` 不能往回走（{:#x} → {v:#x}）", *dot)));
            }
            *dot = v;
        } else if !a.provide || (self.s.refs.contains_key(&a.name) && !self.s.globals.contains_key(&a.name)) {
            // PROVIDE：只在有人引用、又没别处定义时生效
            syms.insert(a.name.clone(), v);
        }
        Ok(())
    }

    fn eval(&self, e: &LExpr, dot: u64, syms: &HashMap<String, u64>) -> Result<u64, TargetError> {
        let ev = |x: &LExpr| self.eval(x, dot, syms);
        Ok(match e {
            LExpr::Num(v) => *v,
            LExpr::Dot => dot,
            LExpr::Sym(name) => *syms.get(name).ok_or_else(|| TargetError::new(format!("链接脚本里的 `{name}` 还没定义")))?,
            LExpr::Neg(a) => ev(a)?.wrapping_neg(),
            LExpr::Not(a) => !ev(a)?,
            LExpr::Bin(op, a, b) => op.apply(ev(a)?, ev(b)?)?,
            LExpr::Cond(c, a, b) => {
                if ev(c)? != 0 {
                    ev(a)?
                } else {
                    ev(b)?
                }
            }
            LExpr::Align(a, base) => {
                let a = ev(a)?.max(1);
                let base = match base {
                    Some(b) => ev(b)?,
                    None => dot,
                };
                base.next_multiple_of(a)
            }
            LExpr::Of(f, name) => {
                let o = self.outs.iter().position(|o| o.name == *name).ok_or_else(|| TargetError::new(format!("链接脚本：{f:?}({name})：没有这个输出节")))?;
                let out = &self.outs[o];
                match f {
                    Of::Addr => out.addr,
                    Of::Sizeof => out.size,
                    Of::Loadaddr => self.extra[o].lma,
                    Of::Alignof => out.align,
                }
            }
            LExpr::Defined(name) => u64::from(syms.contains_key(name) || self.s.globals.contains_key(name)),
            LExpr::Max(a, b) => ev(a)?.max(ev(b)?),
            LExpr::Min(a, b) => ev(a)?.min(ev(b)?),
        })
    }

    /// 各 `PT_LOAD` 与文件偏移；返回（段，文件头与程序头的字节数）
    fn segments(&mut self) -> Result<(Vec<Seg>, u64), TargetError> {
        let a = self.s.arch;
        let page = a.page_size();
        let mut order: Vec<usize> = (0..self.outs.len()).filter(|&o| self.outs[o].flags & SHF_ALLOC != 0).collect();
        order.sort_by_key(|&o| (self.outs[o].addr, o));
        let perm = |s: &OutSec| 4 | if s.flags & SHF_WRITE != 0 { 2 } else { 0 } | if s.flags & SHF_EXECINSTR != 0 { 1 } else { 0 };
        // 先分段（只看地址与权限），才知道程序头有几个
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut last: Option<(u32, bool, u64)> = None;
        for &o in &order {
            let s = &self.outs[o];
            if s.size == 0 {
                if let Some(g) = groups.last_mut() {
                    g.push(o);
                }
                continue;
            }
            let p = perm(s);
            let split = match last {
                None => true,
                Some((lp, nobits, end)) => lp != p || (nobits && !s.nobits) || s.addr < end,
            };
            if split {
                groups.push(Vec::new());
            }
            groups.last_mut().expect("刚放进一组").push(o);
            last = Some((p, s.nobits, s.addr + s.size));
        }
        let c64 = a.class64();
        let headers = if c64 { 64 + (groups.len() as u64 + 1) * 56 } else { 52 + (groups.len() as u64 + 1) * 32 };
        let mut off = headers;
        let mut segs = Vec::new();
        let groups_members: HashSet<usize> = groups.iter().flatten().copied().collect();
        for g in groups {
            let Some(&first) = g.iter().find(|&&o| self.outs[o].size != 0) else { continue };
            let base = self.outs[first].addr;
            // 偏移与地址对页同余
            off += (base.wrapping_sub(off)) % page;
            let seg_off = off;
            let (mut file_end, mut mem_end, mut flags) = (seg_off, base, 0);
            for &o in &g {
                let s = &mut self.outs[o];
                if s.align > page {
                    return Err(TargetError::new(format!("节 {} 要求按 {} 对齐，超过页大小", s.name, s.align)));
                }
                // 0 字节的节同 lld：放在当前的文件位置
                if s.size == 0 {
                    s.offset = file_end;
                    continue;
                }
                s.offset = seg_off + s.addr.saturating_sub(base);
                flags = perm(s);
                mem_end = mem_end.max(s.addr + s.size);
                if !s.nobits {
                    file_end = file_end.max(s.offset + s.size);
                }
            }
            segs.push(Seg { off: seg_off, addr: base, filesz: file_end - seg_off, memsz: mem_end - base, flags });
            off = file_end;
        }
        // 不分配地址的节、不在段里的 0 字节节：偏移放在最后
        for o in 0..self.outs.len() {
            if !groups_members.contains(&o) {
                self.outs[o].offset = off;
            }
        }
        Ok((segs, headers))
    }
}

/// 同 lld 的 `getSectionRank`（RISC-V、`-z relro`）：位越高的类别越靠后
fn rank(s: &OutSec) -> u32 {
    const NOT_ADDR_SET: u32 = 1 << 27;
    const NOT_ALLOC: u32 = 1 << 26;
    const WRITE: u32 = 1 << 14;
    const EXEC_WRITE: u32 = 1 << 13;
    const EXEC: u32 = 1 << 12;
    const RODATA: u32 = 1 << 11;
    const LARGE: u32 = 1 << 9;
    const NOT_RELRO: u32 = 1 << 8;
    const NOT_TLS: u32 = 1 << 7;
    const BSS: u32 = 1 << 6;
    let f = |bit: u64| s.flags & bit != 0;
    let mut r = NOT_ADDR_SET;
    if !f(SHF_ALLOC) {
        return r | NOT_ALLOC;
    }
    let (exec, write) = (f(SHF_EXECINSTR), f(SHF_WRITE));
    if !write && !exec {
        r |= LARGE;
        r |= match s.kind {
            SHT_NOTE => 3,
            SHT_PROGBITS => RODATA,
            _ => 4,
        };
    } else if exec {
        r |= if write { EXEC_WRITE } else { EXEC };
    } else {
        r |= WRITE;
        if !f(SHF_TLS) {
            r |= NOT_TLS;
        }
        let relro = f(SHF_TLS)
            || matches!(s.kind, SHT_INIT_ARRAY | SHT_FINI_ARRAY | SHT_PREINIT_ARRAY)
            || matches!(s.name.as_str(), ".data.rel.ro" | ".bss.rel.ro" | ".ctors" | ".dtors" | ".jcr" | ".eh_frame" | ".fini_array" | ".init_array" | ".preinit_array");
        if !relro {
            r |= NOT_RELRO;
        }
    }
    if s.kind == SHT_NOBITS {
        r |= BSS;
    }
    if s.name == ".sdata" || (s.kind == SHT_NOBITS && s.name != ".sbss") {
        r |= 1;
    }
    r
}

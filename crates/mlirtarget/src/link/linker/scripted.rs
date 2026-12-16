//! 按链接脚本排的映像（[`Session::layout_script`]），语义同 lld：
//!
//! 1. 输入节归入脚本里第一个点中它的输出节（文件模式对文件名或其末段、节模式对节名做通配）；`/DISCARD/` 点中的丢掉。
//!    没点中的（孤儿）按名字归并（有 `SECTIONS` 时不改名），与脚本里同名的输出节也算；COMMON 符号归 `*(COMMON)`，没有就进
//!    `.bss`。脚本里没放进任何东西的输出节：只有 `PROVIDE` 的丢掉，否则继承前一个非空节的可写与否。
//! 2. 孤儿同 lld 的 `findOrphanPos` 插位：按 `getSectionRank` 找最相近的输出节，放在它后面（或前面）。
//! 3. 按命令序列走一遍 `.` 定地址（输出节与赋值交错）；文件偏移与地址对页大小同余。
//!    `MEMORY` 同 lld：输出节的区域取 `> 区域`，否则（有区域时）孤儿接着前一个节的区域、其余取第一个属性相容的区域；
//!    没给地址的节从区域的当前位置开始，放完区域往前推；装载地址取 `AT(…)`、`AT> 区域`，否则同区域里沿用前一个节的
//!    装载偏移（lld 的 `assignOffsets`）。放不下报错。
//! 4. 段：没有 `PHDRS` 时同 lld 的 `createPhdrs`（定地址前，只看输出次序）：`PT_PHDR`、带文件头的 `PT_LOAD`（权限只读的
//!    第一个节并进来），之后权限一变、relro 的一串结束、区域 / 装载区域不同、节有 `AT(…)` 就另起一个 `PT_LOAD`，再加
//!    `PT_GNU_RELRO`、`PT_GNU_STACK`、`PT_NOTE`、`PT_RISCV_ATTRIBUTES`；这个个数就是 `SIZEOF_HEADERS`。定地址后同 lld 的
//!    `allocateHeaders`：第一个节下面那页放得下文件头与程序头就放进第一个段，否则文件头不进段、删掉 `PT_PHDR`；空的 `PT_LOAD` 删掉
//!    （预留的程序头空间不变）。
//!    有 `PHDRS` 时只输出脚本里的段（同 lld 的 `createPhdrs`）：节放进 `:段` 列出的段，没列的沿用前一个节的；
//!    `FILEHDR` / `PHDRS` 把文件头与程序头放在第一个节下面的页里；文件偏移同 lld 的 `computeFileOffset`。
//!    `p_paddr` 是段里第一个节的装载地址（或段的 `AT(…)`）。
//!
//! 不支持：脚本表达式引用输入文件里的符号。

use crate::{ElfArch, LinkArch};
use std::collections::{HashMap, HashSet};

use super::super::script::{Assign, Cmd, Item, LExpr, Of, OutSec as ScriptSec, Region, Script, glob};
use super::{Bounds, Def, Image, input_kind, OUT_FLAGS, OutSec, PT_GNU_RELRO, PT_GNU_STACK, PT_LOAD, PT_NOTE, PT_PHDR, PT_TLS, Placer, SHF_EXECINSTR, SHF_WRITE, SHT_PROGBITS, Seg, Session, out_name};
use crate::TargetError;
use super::riscv_attrs::SHT_RISCV_ATTRIBUTES;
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
    /// 链接器合成的 GOT：字节数、对齐
    Got(u64, u64),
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
    /// `MEMORY` 区域：地址所在、装载地址所在（下标）
    mem: Option<usize>,
    lma_region: Option<usize>,
    /// 放进 `PHDRS` 的哪些段（下标）
    phdrs: Vec<usize>,
}

/// 布局过程中的状态
struct Lay<'s, 'l, A> {
    s: &'s Session<'l, A>,
    script: &'s Script,
    /// 各 `MEMORY` 区域的（起点, 长度, 当前位置）
    regions: Vec<(u64, u64, u64)>,
    outs: Vec<OutSec>,
    extra: Vec<Extra>,
    slots: Vec<Slot>,
    /// `SIZEOF_HEADERS` 的值（定地址前按要建的程序头个数算好）
    sizeof_headers: u64,
}

impl<A: LinkArch> Session<'_, A> {
    /// 按链接脚本 `script` 定地址
    pub(super) fn layout_script(&self, script: &Script) -> Result<Image, TargetError> {
        let mut l = Lay { s: self, script, regions: Vec::new(), outs: Vec::new(), extra: Vec::new(), slots: Vec::new(), sizeof_headers: 0 };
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
        // GOT：大小先定好，作为 `.got` / `.got.plt` 输出节（脚本里的或孤儿）开头的一块
        let (got, got_plt) = {
            let place: HashMap<(usize, usize), (usize, u64)> = l.extra.iter().enumerate().flat_map(|(o, e)| e.pieces.iter().filter_map(move |p| if let Piece::Input(fi, si) = p { Some(((*fi, *si), (o, 0))) } else { None })).collect();
            let plan = self.got_plan(&place)?;
            let word = if self.arch.class64() { 8 } else { 4 };
            let mut put = |name: &str, size: u64| {
                let o = l.out_named(name);
                l.extra[o].pieces.insert(0, Piece::Got(size, word));
                o
            };
            let got = plan.got.map(|size| (put(".got", size), plan.slots));
            (got, plan.got_plt.map(|size| put(".got.plt", size)))
        };
        l.attributes(first_orphan);
        l.insert_orphans(first_orphan);
        l.assign_regions()?;
        l.assign_phdrs()?;
        // `.riscv.attributes`：不分配地址、不在命令序列里，文件偏移在分配地址的节之后
        let attrs = self.riscv_attributes()?;
        let attrs_out = attrs.as_ref().map(|b| {
            let o = l.new_out(".riscv.attributes", None);
            l.outs[o] = OutSec { size: b.len() as u64, entsize: Some(0), ..OutSec::new(".riscv.attributes", SHT_RISCV_ATTRIBUTES, 0) };
            o
        });
        // 程序头先按次序与权限定好个数（`SIZEOF_HEADERS` 要用）
        let plans = l.plan_phdrs(attrs_out);
        l.sizeof_headers = header_size(self.arch.class64(), plans.len());
        // 定地址
        let mut place = HashMap::new();
        let mut commons = HashMap::new();
        let mut fills = Vec::new();
        let mut placer = Placer::default();
        let script_syms = l.addresses(&mut place, &mut commons, &mut fills, &mut placer)?;
        let (segments, headers) = l.finish_phdrs(plans, &script_syms)?;
        let alloc: Vec<&OutSec> = l.outs.iter().filter(|o| o.flags & SHF_ALLOC != 0).collect();
        let lo = alloc.iter().map(|o| o.addr).min().unwrap_or(0);
        let end_of = |o: &&OutSec| o.addr + o.size;
        let text_end = alloc.iter().filter(|o| o.flags & SHF_EXECINSTR != 0).map(end_of).max().unwrap_or(lo);
        let data_end = alloc.iter().filter(|o| !o.nobits).map(end_of).max().unwrap_or(lo);
        let end = alloc.iter().map(end_of).max().unwrap_or(lo);
        // 文件头的地址：放进了某个 PT_LOAD（PHDRS 的 FILEHDR）就是那个段的起点，否则同 lld 为 0
        let ehdr = segments.iter().find(|g| g.kind == PT_LOAD && g.off == 0 && g.filesz > 0).map_or(0, |g| g.addr);
        let bounds = Bounds { base: lo, ehdr, text_end, data_end, end };
        fills.extend(placer.patches);
        if let (Some(o), Some(b)) = (attrs_out, attrs) {
            fills.push((o, 0, b));
        }
        let mut order = l.out_order();
        order.extend((0..l.outs.len()).filter(|o| !order.contains(o)).collect::<Vec<_>>());
        let img = Image { outs: l.outs, order, place, symbols: HashMap::new(), symbol_info: HashMap::new(), got, got_plt, segments, headers, fills, merged: placer.merged };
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

impl<A: LinkArch> Lay<'_, '_, A> {
    fn new_out(&mut self, name: &str, script: Option<ScriptSec>) -> usize {
        self.outs.push(OutSec::new(name, SHT_NOBITS, 0));
        self.extra.push(Extra { pieces: Vec::new(), script, rank: 0, inputs: false, lma: 0, mem: None, lma_region: None, phdrs: Vec::new() });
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
            let (mut kind, mut flags, mut align, mut inputs, mut entsize) = (SHT_NOBITS, 0u64, 1u64, false, None);
            for p in &self.extra[o].pieces {
                match p {
                    Piece::Input(fi, si) => {
                        let sec = &s.files[*fi].sections()[*si];
                        let sec_kind = input_kind(sec);
                        inputs = true;
                        flags |= sec.flags & OUT_FLAGS;
                        entsize = Some(if entsize.is_none_or(|e| e == sec.entsize) { sec.entsize } else { 0 });
                        align = align.max(sec.align.max(1));
                        if sec_kind != SHT_NOBITS && (kind == SHT_NOBITS || sec_kind != SHT_PROGBITS) {
                            kind = sec_kind;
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
                    Piece::Got(_, a) => {
                        inputs = true;
                        flags |= SHF_ALLOC | SHF_WRITE;
                        align = align.max(*a);
                        if kind == SHT_NOBITS {
                            kind = SHT_PROGBITS;
                        }
                    }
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
            out.entsize = entsize;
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

    /// lld 的 `findOrphanPos`：找 rank 最接近（异或后前导零最多）的锚，rank 不小于锚（或有 PHDRS / MEMORY）就往后挪过同样接近的，
    /// 否则放在锚前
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
        // 有 PHDRS 或 MEMORY 时一律放在锚后面（lld 的 mustAfter：不改前一个段的权限、接着锚的区域）
        let must_after = !self.script.phdrs.is_empty() || !self.script.regions.is_empty();
        if self.extra[anchor].rank <= rank_o || must_after {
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

    /// 命令序列里的输出节，按次序
    fn out_order(&self) -> Vec<usize> {
        self.slots.iter().filter_map(|x| if let Slot::Out(o) = x { Some(*o) } else { None }).collect()
    }

    /// 各输出节的 `MEMORY` 区域（lld 的 `adjustSectionsAfterSorting` + `findMemoryRegion`）
    fn assign_regions(&mut self) -> Result<(), TargetError> {
        let sc = self.script;
        let find = |n: &str| sc.region(n).ok_or_else(|| TargetError::new(format!("链接脚本：没有声明 MEMORY 区域 `{n}`")));
        let mut hint = None;
        for o in self.out_order() {
            let sec = self.extra[o].script.clone();
            if let Some(n) = sec.as_ref().and_then(|x| x.lma_region.as_deref()) {
                self.extra[o].lma_region = Some(find(n)?);
            }
            let flags = self.outs[o].flags;
            let (mem, next) = if flags & SHF_ALLOC == 0 {
                (None, None)
            } else if let Some(n) = sec.as_ref().and_then(|x| x.region.as_deref()) {
                let m = find(n)?;
                (Some(m), Some(m))
            } else if sc.regions.is_empty() {
                (None, None)
            } else if sec.is_none() && hint.is_some() {
                (hint, hint)
            } else if let Some(m) = sc.regions.iter().position(|r: &Region| r.compatible(flags)) {
                (Some(m), None)
            } else {
                return Err(TargetError::new(format!("链接脚本：输出节 {} 没有可放的 MEMORY 区域", self.outs[o].name)));
            };
            self.extra[o].mem = mem;
            hint = next;
        }
        Ok(())
    }

    /// 各输出节放进 `PHDRS` 的哪些段：没列的沿用前一个节的（只给分配地址的节），开头缺省为第一个 `PT_LOAD`
    /// （lld 的 `maybePropagatePhdrs`）
    fn assign_phdrs(&mut self) -> Result<(), TargetError> {
        let sc = self.script;
        if sc.phdrs.is_empty() {
            if let Some(sec) = self.extra.iter().filter_map(|e| e.script.as_ref()).find(|x| !x.phdrs.is_empty()) {
                return Err(TargetError::new(format!("链接脚本：输出节 {} 用了 `:{}`，但没有 PHDRS", sec.name, sec.phdrs[0])));
            }
            return Ok(());
        }
        let mut def: Vec<usize> = sc.phdrs.iter().position(|p| p.kind == PT_LOAD).into_iter().collect();
        for o in self.out_order() {
            let names = self.extra[o].script.as_ref().map(|x| x.phdrs.clone()).unwrap_or_default();
            if names.is_empty() {
                if self.outs[o].flags & SHF_ALLOC != 0 {
                    self.extra[o].phdrs = def.clone();
                }
                continue;
            }
            let ids = names
                .iter()
                .map(|n| sc.phdrs.iter().position(|p| p.name == *n).ok_or_else(|| TargetError::new(format!("链接脚本：输出节 {} 的段 `:{n}` 没在 PHDRS 里声明", self.outs[o].name))))
                .collect::<Result<Vec<_>, _>>()?;
            self.extra[o].phdrs = ids.clone();
            def = ids;
        }
        Ok(())
    }

    /// 区域 `m` 往前推 `n` 字节
    fn expand(&mut self, m: Option<usize>, n: u64) {
        if let Some(m) = m {
            self.regions[m].2 += n;
        }
    }

    /// 按命令序列走一遍 `.`：各输出节的地址与大小、输入节与 COMMON 的位置、数据项；返回脚本赋值定义的符号
    fn addresses(&mut self, place: &mut HashMap<(usize, usize), (usize, u64)>, commons: &mut HashMap<String, (usize, u64)>, fills: &mut Vec<(usize, u64, Vec<u8>)>, placer: &mut Placer) -> Result<HashMap<String, u64>, TargetError> {
        let s = self.s;
        let mut dot = 0u64;
        let mut syms: HashMap<String, u64> = HashMap::new();
        let mut lma_offset = 0i64;
        let mut datas = Vec::new();
        // 区域的起点与长度在开头算好（只能用常量与前面的区域）
        for r in &self.script.regions {
            let origin = self.eval(&r.origin, 0, &syms)?;
            let length = self.eval(&r.length, 0, &syms)?;
            self.regions.push((origin, length, origin));
        }
        // 前一个节的区域、装载区域（lld 的 AddressState）；`.tbss` 不占 `.`，接连的几个从上一个的末尾接着放（`tbss_addr`）
        let (mut cur_mem, mut cur_lma): (Option<usize>, Option<usize>) = (None, None);
        let mut tbss_addr = 0u64;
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
            let (mem, lma_region) = (self.extra[o].mem, self.extra[o].lma_region);
            let same_mem = cur_mem == mem;
            let prev_lma_default = cur_lma.is_none();
            (cur_mem, cur_lma) = (mem, lma_region);
            let addr = sec.as_ref().and_then(|x| x.addr.as_ref());
            let tbss = tbss(&self.outs[o]);
            let saved_dot = dot;
            if tbss && addr.is_none() {
                if tbss_addr == 0 {
                    tbss_addr = dot;
                } else {
                    dot = tbss_addr;
                }
            } else if alloc {
                if let (Some(m), None) = (mem, addr) {
                    dot = self.regions[m].2;
                }
                if let Some(e) = addr {
                    dot = self.eval(e, dot, &syms)?;
                }
                if let Some(m) = mem {
                    let cur = self.regions[m].2;
                    self.expand(Some(m), dot.saturating_sub(cur));
                }
            }
            let start = match addr {
                Some(_) => dot,
                None => {
                    let aligned = dot.next_multiple_of(align.max(1));
                    if alloc {
                        self.expand(mem, aligned - dot);
                        if lma_region != mem {
                            self.expand(lma_region, aligned - dot);
                        }
                    }
                    aligned
                }
            };
            // 装载偏移（lld：AT(…) 或 AT> 重算；否则同区域、前后都没有装载区域时沿用，不然清零）
            if let Some(e) = sec.as_ref().and_then(|x| x.lma.as_ref()) {
                lma_offset = self.eval(e, start, &syms)? as i64 - start as i64;
            } else if let Some(r) = lma_region {
                let cur = self.regions[r].2;
                let lma_start = cur.next_multiple_of(align.max(1));
                self.expand(Some(r), lma_start - cur);
                lma_offset = lma_start as i64 - start as i64;
            } else if !same_mem || !prev_lma_default {
                lma_offset = 0;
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
                    Piece::Got(size, _) => {
                        // 在节开头（插入时放在第一位），`.got` / `.got.plt` 的地址就是它们的起点
                        here += size;
                    }
                }
            }
            let out = &mut self.outs[o];
            out.align = align;
            out.addr = start;
            out.size = here - start;
            self.extra[o].lma = start.wrapping_add_signed(lma_offset);
            if tbss {
                tbss_addr = here;
                dot = saved_dot;
            } else if alloc {
                dot = here;
                self.expand(mem, here - start);
                if lma_region != mem {
                    self.expand(lma_region, here - start);
                }
                self.check_region(o, mem, start, here - start)?;
                let lma = self.extra[o].lma;
                self.check_region(o, lma_region, lma, here - start)?;
            }
        }
        // 数据项的值要等地址都定了才算
        for (o, at, n, e, here) in datas {
            let v = self.eval(&e, here, &syms)?;
            fills.push((o, at, v.to_le_bytes()[..usize::from(n)].to_vec()));
        }
        Ok(syms)
    }

    /// 输出节 `o`（起点 `at`、`size` 字节）放得进区域 `m`（lld 的 `checkMemoryRegion`）
    fn check_region(&self, o: usize, m: Option<usize>, at: u64, size: u64) -> Result<(), TargetError> {
        let Some(m) = m else { return Ok(()) };
        let (origin, length, _) = self.regions[m];
        let name = &self.script.regions[m].name;
        let sec = &self.outs[o].name;
        if at < origin {
            return Err(TargetError::new(format!("链接脚本：输出节 {sec} 的地址 {at:#x} 在 MEMORY 区域 {name} 的起点 {origin:#x} 之前")));
        }
        let end = at - origin + size;
        if end > length {
            return Err(TargetError::new(format!("链接脚本：输出节 {sec} 放不进 MEMORY 区域 {name}：超出 {} 字节", end - length)));
        }
        Ok(())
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
            LExpr::Of(f @ (Of::Origin | Of::Length), name) => {
                let m = self.script.region(name).ok_or_else(|| TargetError::new(format!("链接脚本：{f:?}({name})：没有这个 MEMORY 区域")))?;
                let &(origin, length, _) = self.regions.get(m).ok_or_else(|| TargetError::new(format!("链接脚本：{f:?}({name})：区域还没算出来")))?;
                if *f == Of::Origin { origin } else { length }
            }
            LExpr::Of(f, name) => {
                let o = self.outs.iter().position(|o| o.name == *name).ok_or_else(|| TargetError::new(format!("链接脚本：{f:?}({name})：没有这个输出节")))?;
                let out = &self.outs[o];
                match f {
                    Of::Addr => out.addr,
                    Of::Sizeof => out.size,
                    Of::Loadaddr => self.extra[o].lma,
                    Of::Alignof => out.align,
                    Of::Origin | Of::Length => unreachable!("上面已处理"),
                }
            }
            LExpr::Defined(name) => u64::from(syms.contains_key(name) || self.s.globals.contains_key(name)),
            LExpr::Max(a, b) => ev(a)?.max(ev(b)?),
            LExpr::Min(a, b) => ev(a)?.min(ev(b)?),
            LExpr::SizeofHeaders => self.sizeof_headers,
            LExpr::PageSize => self.s.arch.page_size(),
        })
    }

    /// 要建的程序头（lld 的 `createPhdrs` / `LinkerScript::createPhdrs`；定地址前做，只看输出节的次序、权限、区域）：
    /// 有 `PHDRS` 就是脚本里的段；否则 `PT_PHDR`、带文件头的 `PT_LOAD`（权限相容的第一个节并进来）、各 `PT_LOAD`
    /// （权限一变、relro 的一串结束、区域 / 装载区域不同、节有 `AT(…)` 就另起）、`PT_GNU_RELRO`、`PT_GNU_STACK`、`PT_NOTE`
    fn plan_phdrs(&self, attrs: Option<usize>) -> Vec<Plan> {
        let phdrs = &self.script.phdrs;
        let order: Vec<usize> = self.out_order().into_iter().filter(|&o| self.outs[o].flags & SHF_ALLOC != 0).collect();
        if !phdrs.is_empty() {
            let explicit = phdrs.iter().any(|p| p.filehdr || p.headers);
            let mut plans: Vec<Plan> = phdrs
                .iter()
                .map(|p| Plan { kind: p.kind, flags: 4, add: true, given: p.flags.clone(), at: p.at.clone(), relro: false, members: if explicit && (p.filehdr || p.headers) { vec![Member::Headers] } else { Vec::new() } })
                .collect();
            for &o in &order {
                for &i in &self.extra[o].phdrs {
                    plans[i].members.push(Member::Out(o));
                }
            }
            // lld 的 addPhdrForSection 在 PHDRS 时也加
            plans.extend(attrs.map(|o| Plan { kind: SHT_RISCV_ATTRIBUTES, flags: 4, add: false, given: None, at: None, relro: false, members: vec![Member::Out(o)] }));
            return plans;
        }
        let perm = |o: usize| perm(&self.outs[o]);
        let new = |kind: u32, flags: u32, members: Vec<Member>| Plan { kind, flags, add: false, given: None, at: None, relro: false, members };
        let mut plans = vec![new(PT_PHDR, 4, vec![Member::Phdrs]), new(PT_LOAD, 4, vec![Member::Headers])];
        // relro 的各串，以及每串结束后的第一个节
        let mut relros: Vec<Vec<usize>> = Vec::new();
        let mut relro_ends = HashSet::new();
        let mut active = false;
        // `.tbss` 不进任何 PT_LOAD（lld 的 needsPtLoad），由 PT_TLS 管
        let loads: Vec<usize> = order.iter().copied().filter(|&o| !tbss(&self.outs[o])).collect();
        for &o in &loads {
            if relro(&self.outs[o]) {
                if !active {
                    relros.push(Vec::new());
                    active = true;
                }
                relros.last_mut().expect("刚放进一串").push(o);
            } else if active {
                active = false;
                relro_ends.insert(o);
            }
        }
        let mut load = Some(1);
        let mut flags = 4;
        for &o in &loads {
            let nf = perm(o);
            if flags != nf {
                load = None;
            }
            let e = &self.extra[o];
            let lma_expr = e.script.as_ref().is_some_and(|x| x.lma.is_some());
            let join = load.is_some_and(|l| {
                let first = plans[l].members[0];
                let (mem, lma_region) = match first {
                    Member::Out(f) => (self.extra[f].mem, self.extra[f].lma_region),
                    _ => (None, None),
                };
                let only_headers = plans[l].members.last() == Some(&Member::Headers);
                !relro_ends.contains(&o) && e.mem == mem && ((!lma_expr && e.lma_region == lma_region) || only_headers)
            });
            match load {
                Some(l) if join => {
                    plans[l].flags |= nf;
                    plans[l].members.push(Member::Out(o));
                }
                _ => {
                    plans.push(new(PT_LOAD, nf, vec![Member::Out(o)]));
                    load = Some(plans.len() - 1);
                    flags = nf;
                }
            }
        }
        let tls: Vec<Member> = order.iter().copied().filter(|&o| self.outs[o].flags & SHF_TLS != 0).map(Member::Out).collect();
        if !tls.is_empty() {
            plans.push(new(PT_TLS, 4, tls));
        }
        for run in relros {
            plans.push(Plan { relro: true, ..new(PT_GNU_RELRO, 4, run.into_iter().map(Member::Out).collect()) });
        }
        plans.push(new(PT_GNU_STACK, 6, Vec::new()));
        // 每串相邻、对齐相同的 SHT_NOTE 节一个 PT_NOTE
        let mut note: Option<usize> = None;
        for &o in &order {
            let s = &self.outs[o];
            if s.kind != SHT_NOTE {
                note = None;
                continue;
            }
            let lma_expr = self.extra[o].script.as_ref().is_some_and(|x| x.lma.is_some());
            match note {
                Some(n) if !lma_expr && matches!(plans[n].members.last(), Some(&Member::Out(p)) if self.outs[p].align == s.align) => plans[n].members.push(Member::Out(o)),
                _ => {
                    plans.push(new(PT_NOTE, 4, vec![Member::Out(o)]));
                    note = Some(plans.len() - 1);
                }
            }
        }
        // `PT_RISCV_ATTRIBUTES`（lld 的 addPhdrForSection，与节类型同值）
        plans.extend(attrs.map(|o| new(SHT_RISCV_ATTRIBUTES, 4, vec![Member::Out(o)])));
        plans
    }

    /// 定好地址后的程序头与文件偏移（lld 的 `allocateHeaders` / `removeEmptyPTLoad` / `assignFileOffsets` / `setPhdrs`）；
    /// `plans` 来自 [`Self::plan_phdrs`]；返回（程序头，文件头与程序头预留的字节数）。预留按 `plans` 的个数算（同 lld，
    /// 删掉的 `PT_PHDR`、空 `PT_LOAD` 仍占位置）
    fn finish_phdrs(&mut self, mut plans: Vec<Plan>, syms: &HashMap<String, u64>) -> Result<(Vec<Seg>, u64), TargetError> {
        let a = self.s.arch;
        let (page, c64) = (a.page_size(), a.class64());
        let word = if c64 { 8 } else { 4 };
        let headers = self.sizeof_headers;
        let ehdr_size = header_size(c64, 0);
        let order: Vec<usize> = self.out_order().into_iter().filter(|&o| self.outs[o].flags & SHF_ALLOC != 0).collect();
        // 文件头与程序头放在第一个节下面的页里（没有 PHDRS 时只在不多占一页时放）
        let min = order.iter().map(|&o| self.outs[o].addr).min().unwrap_or(u64::MAX);
        let explicit = plans.iter().any(|p| p.members.contains(&Member::Headers)) && !self.script.phdrs.is_empty();
        let has_sections = self.script.cmds.iter().any(|c| matches!(c, Cmd::Section(_)));
        let base = if has_sections && !explicit { min / page * page } else { 0 };
        let header_addr = if plans.iter().any(|p| p.members.contains(&Member::Headers)) && min != u64::MAX && headers <= min - base {
            Some((min - headers) / page * page)
        } else {
            if explicit {
                return Err(TargetError::new("链接脚本：PHDRS 要求的文件头与程序头放不下（第一个节的地址太低）"));
            }
            for p in &mut plans {
                p.members.retain(|&m| m != Member::Headers);
            }
            plans.retain(|p| p.kind != PT_PHDR);
            None
        };
        // （偏移以外的）地址、大小
        let addr_of = |l: &Self, m: Member| match m {
            Member::Headers => header_addr.unwrap_or(0),
            Member::Phdrs => header_addr.unwrap_or(0) + ehdr_size,
            Member::Out(o) => l.outs[o].addr,
        };
        let size_of = |l: &Self, m: Member| match m {
            Member::Headers => headers,
            Member::Phdrs => headers - ehdr_size,
            Member::Out(o) => l.outs[o].size,
        };
        // 空的 PT_LOAD 不要（lld 的 removeEmptyPTLoad）
        plans.retain(|p| p.kind != PT_LOAD || matches!((p.members.first(), p.members.last()), (Some(&f), Some(&l)) if addr_of(self, l) + size_of(self, l) != addr_of(self, f)));
        // 各节所在的 PT_LOAD（多个时取最后一个，同 lld）
        let mut load_of: HashMap<Member, usize> = HashMap::new();
        for (i, p) in plans.iter().enumerate() {
            if p.kind == PT_LOAD {
                for &m in &p.members {
                    load_of.insert(m, i);
                }
            }
        }
        // 文件偏移（lld 的 computeFileOffset）；`PT_TLS` 的第一个节即使不占文件字节也要按对齐给偏移
        let tls_first = plans.iter().find(|p| p.kind == PT_TLS).and_then(|p| p.members.first().copied());
        let mut off = headers;
        for &o in &order {
            let m = Member::Out(o);
            let load = load_of.get(&m).copied();
            let (addr, nobits, size, align) = (self.outs[o].addr, self.outs[o].nobits, self.outs[o].size, self.outs[o].align.max(1));
            if align > page {
                return Err(TargetError::new(format!("节 {} 要求按 {align} 对齐，超过页大小", self.outs[o].name)));
            }
            off = match load {
                Some(l) if plans[l].members.first() == Some(&m) => off + addr.wrapping_sub(off) % page,
                _ if nobits && tls_first != Some(m) => off,
                None => off.next_multiple_of(align),
                Some(l) => {
                    let first = plans[l].members[0];
                    let first_off = match first {
                        Member::Headers => 0,
                        Member::Phdrs => ehdr_size,
                        Member::Out(f) => self.outs[f].offset,
                    };
                    first_off + addr - addr_of(self, first)
                }
            };
            self.outs[o].offset = off;
            if !nobits {
                off += size;
            }
        }
        for o in 0..self.outs.len() {
            if self.outs[o].flags & SHF_ALLOC == 0 {
                self.outs[o].offset = off;
            }
        }
        // 各段（lld 的 setPhdrs）
        let mut segs = Vec::new();
        for p in &plans {
            let given = match &p.given {
                Some(e) => Some(u32::try_from(self.eval(e, 0, syms)?).map_err(|_| TargetError::new("PHDRS：FLAGS 太大"))?),
                None => None,
            };
            let mut flags = given.unwrap_or(p.flags);
            let mut align = if p.kind == PT_LOAD { page } else { 0 };
            for &m in &p.members {
                match m {
                    Member::Headers | Member::Phdrs => align = align.max(word),
                    Member::Out(o) => {
                        align = align.max(self.outs[o].align);
                        if p.add && given.is_none() {
                            flags |= perm(&self.outs[o]);
                        }
                    }
                }
            }
            if p.relro {
                align = 1;
            }
            let mut seg = Seg { kind: p.kind, off: 0, addr: 0, paddr: 0, filesz: 0, memsz: 0, flags, align };
            if let (Some(&first), Some(&last)) = (p.members.first(), p.members.last()) {
                // （偏移, 地址, 大小, 不占文件）
                let info = |m: Member| match m {
                    Member::Headers => (0, addr_of(self, m), headers, false),
                    Member::Phdrs => (ehdr_size, addr_of(self, m), headers - ehdr_size, false),
                    Member::Out(o) => (self.outs[o].offset, self.outs[o].addr, self.outs[o].size, self.outs[o].nobits),
                };
                let (f_off, f_addr, _, _) = info(first);
                let (l_off, l_addr, l_size, l_nobits) = info(last);
                seg.off = f_off;
                seg.addr = f_addr;
                seg.filesz = l_off - f_off + if l_nobits { 0 } else { l_size };
                seg.memsz = l_addr + l_size - f_addr;
                // 装载地址：段的 AT(…)，否则第一个节的（文件头沿用段里第一个节的装载偏移）
                let lma_offset = p.members.iter().find_map(|&m| if let Member::Out(o) = m { Some(self.extra[o].lma.wrapping_sub(self.outs[o].addr)) } else { None }).unwrap_or(0);
                seg.paddr = match &p.at {
                    Some(e) => self.eval(e, 0, syms)?,
                    None => f_addr.wrapping_add(lma_offset),
                };
            }
            segs.push(seg);
        }
        Ok((segs, headers))
    }
}

/// 线程局部、不占文件字节的输出节（`.tbss`）
fn tbss(s: &OutSec) -> bool {
    s.flags & SHF_TLS != 0 && s.nobits
}

/// 输出节的段权限
fn perm(s: &OutSec) -> u32 {
    4 | if s.flags & SHF_WRITE != 0 { 2 } else { 0 } | if s.flags & SHF_EXECINSTR != 0 { 1 } else { 0 }
}

/// 文件头与 `n` 个程序头的字节数
fn header_size(c64: bool, n: usize) -> u64 {
    if c64 { 64 + n as u64 * 56 } else { 52 + n as u64 * 32 }
}

/// 段里的一员：文件头与程序头、只是程序头（`PT_PHDR`），或一个输出节
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Member {
    Headers,
    Phdrs,
    Out(usize),
}

/// 一个要建的程序头（lld 的 `PhdrEntry`）
struct Plan {
    kind: u32,
    /// 权限；`add` 为真时再或上成员节的（`PHDRS` 没给 `FLAGS` 时）
    flags: u32,
    add: bool,
    /// `PHDRS` 的 `FLAGS(…)`、`AT(…)`
    given: Option<LExpr>,
    at: Option<LExpr>,
    /// `PT_GNU_RELRO`：对齐为 1
    relro: bool,
    /// 成员，按输出次序
    members: Vec<Member>,
}

/// 同 lld 的 `isRelroSection`（`-z relro` 缺省开）：可写的 TLS、init / fini 数组、`.got`、`.data.rel.ro` 等
fn relro(s: &OutSec) -> bool {
    let f = |bit: u64| s.flags & bit != 0;
    f(SHF_ALLOC)
        && f(SHF_WRITE)
        && (f(SHF_TLS)
            || matches!(s.kind, SHT_INIT_ARRAY | SHT_FINI_ARRAY | SHT_PREINIT_ARRAY)
            || matches!(s.name.as_str(), ".got" | ".data.rel.ro" | ".bss.rel.ro" | ".ctors" | ".dtors" | ".jcr" | ".eh_frame" | ".fini_array" | ".init_array" | ".preinit_array"))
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
        if !relro(s) {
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

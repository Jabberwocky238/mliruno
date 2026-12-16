//! 代码缓存（SPEC 8.5.2）：分配、装入、失效、回收

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;

use super::exec_memory::ExecMemory;
use super::host::Host;
use super::segment::Segment;
use super::{CodeBlock, CodeId, CodeReloc, CodeState, CodeTier, Dependency, DependsOn, Freed, JitFn};
use crate::{Arch, ElfArch, LinkArch, RelocValue, TargetError};

/// 各区的缺省大小：桩 8MiB、基线 56MiB、优化 64MiB（合计 128MiB，都在 aarch64 `bl` 的 ±128MiB 内），数据 64MiB
const STUB: usize = 8 << 20;
const BASELINE: usize = 56 << 20;
const OPTIMIZED: usize = 64 << 20;
const DATA: usize = 64 << 20;
/// 数据区与代码区的最远距离（x86 rip 相对 ±2GiB，aarch64 `adrp` ±4GiB）
const REACH: u64 = 1 << 31;
/// 归还物理页的粒度（Apple Silicon 的页是 16KiB，4KiB 页的系统按 16KiB 还也对）
const PAGE: usize = 16 << 10;

/// 代码缓存：由调用方持有（不是全局的，同一进程可以有多个）。
///
/// - 预留一大块连续地址，分成桩、基线、优化三段（[`CodeTier`]）；旁边一块数据区放数据对象与 GOT 槽。元数据在普通内存里。
/// - 装入（[`CodeCache::install`]）：分配、复制、填重定位、刷指令缓存、发布，都由持有 `&mut` 的线程做，不用锁。
/// - 每个函数一个**入口桩**（桩里带 8 字节的目标槽）：对函数的调用、取地址都指向桩，换版本 / 失效只改槽，不改指令。
///   调宿主进程里函数的调用也经桩（跳板），够不着也能调。
/// - 回收分两步：[`CodeCache::retire`] 标记，[`CodeCache::collect`] 真正释放（填陷阱指令、还回空闲表、整段空了把物理页还给系统）。
///   [`JitFn`] 借用缓存，句柄还在时编译不过。代码里有绝对地址与返回地址，不移动、不压缩。
pub struct CodeCache<A: LinkArch = Arch> {
    arch: A,
    host: Host,
    mem: ExecMemory,
    /// 桩段、基线段、优化段（偏移相对代码区）
    stubs: Segment,
    baseline: Segment,
    optimized: Segment,
    /// 数据段（偏移相对数据区）
    data: Segment,
    /// 陷阱桩的地址：退役代码的入口槽改指这里
    trap: u64,
    entries: Vec<Entry>,
    /// 入口槽（每个函数一个，函数名 → 槽）
    slots: HashMap<String, Slot>,
    /// 数据对象：名字 →（地址，属于哪一块）
    objects: HashMap<String, (u64, CodeId)>,
    /// 调宿主函数用的跳板：名字 → 桩地址
    trampolines: HashMap<String, u64>,
    /// GOT 槽：名字 → 槽地址
    got: HashMap<String, u64>,
    deps: Vec<Dependency>,
}

/// 装进来的一块
#[derive(Debug)]
struct Entry {
    region: Region,
    /// 在所在区里的偏移与占的字节数
    at: usize,
    size: usize,
    state: CodeState,
    /// 块定义的符号（代码块是函数，数据块是数据对象）
    symbols: Vec<String>,
    /// `.eh_frame` 在数据区里的偏移与字节数
    eh: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
    Code(CodeTier),
    Data,
}

/// 一个函数的入口槽
#[derive(Debug)]
struct Slot {
    /// 入口桩的地址
    stub: u64,
    /// 槽现在指向的地址
    target: u64,
    /// 槽指向的那块（指向解析 / 编译桩或陷阱时为 `None`）
    owner: Option<CodeId>,
}

impl CodeCache {
    /// 本 crate 的架构 `arch` 的代码缓存，各区取缺省大小。`arch` 须是本进程所在的架构（只支持 64 位的 aarch64 / riscv64 / x86-64）
    pub fn new(arch: impl Into<Arch>) -> Result<Self, TargetError> {
        Self::with_sizes(arch.into(), STUB, BASELINE, OPTIMIZED, DATA)
    }
}

impl<A: LinkArch> CodeCache<A> {
    /// 架构 `arch`（可以是外部 crate 实现 [`LinkArch`] 的类型）的代码缓存，各区取缺省大小；`arch` 须是本进程所在的架构
    pub fn for_arch(arch: A) -> Result<Self, TargetError> {
        Self::with_sizes(arch, STUB, BASELINE, OPTIMIZED, DATA)
    }

    /// JIT 装入时跳过的重定位（[`LinkArch::jit_ignored`]）
    pub(super) fn jit_ignored(&self) -> &[u32] {
        self.arch.jit_ignored()
    }

    /// 同 [`CodeCache::new`]，指定桩、基线、优化三段与数据区的字节数
    pub fn with_sizes(arch: A, stub: usize, baseline: usize, optimized: usize, data: usize) -> Result<Self, TargetError> {
        let host = Host::of(arch.machine(), arch.class64()).ok_or_else(|| TargetError::new("JIT：只支持 64 位的 aarch64、riscv64、x86-64"))?;
        if !host.is_native() {
            return Err(TargetError::new(format!("JIT：本进程不是跑在 {host:?} 上，装进去的代码不能执行")));
        }
        let mem = ExecMemory::reserve(stub + baseline + optimized, data, REACH)?;
        let mut c = Self {
            arch,
            host,
            mem,
            stubs: Segment::new(0, stub),
            baseline: Segment::new(stub, baseline),
            optimized: Segment::new(stub + baseline, optimized),
            data: Segment::new(0, data),
            trap: 0,
            entries: Vec::new(),
            slots: HashMap::new(),
            objects: HashMap::new(),
            trampolines: HashMap::new(),
            got: HashMap::new(),
            deps: Vec::new(),
        };
        let (at, size) = c.stubs.alloc(16, 16).ok_or_else(|| TargetError::new("JIT：桩段放不下"))?;
        let trap = c.host.trap(size);
        c.mem.write_code(at, &trap);
        c.trap = c.mem.code_base() + at as u64;
        Ok(c)
    }

    /// 只建函数 `name` 的入口桩、槽指向 `redirect`（懒编译：调用先进编译桩，编完 [`CodeCache::install`] 时槽改指真入口）；
    /// 返回桩地址。已有槽时把槽改指 `redirect`
    pub fn reserve(&mut self, name: &str, redirect: u64) -> Result<u64, TargetError> {
        let stub = self.slot(name)?;
        self.point(name, redirect, None);
        Ok(stub)
    }

    /// 装入一块代码（同 [`CodeCache::install_module`] 只装一块）
    pub fn install(&mut self, tier: CodeTier, block: &CodeBlock, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<CodeId, TargetError> {
        Ok(self.install_module(tier, core::slice::from_ref(block), &[], resolve)?[0])
    }

    /// 装入一块数据（同 [`CodeCache::install_module`] 只装一块数据）
    pub fn install_data(&mut self, block: &CodeBlock, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<CodeId, TargetError> {
        Ok(self.install_module(CodeTier::Baseline, &[], core::slice::from_ref(block), resolve)?[0])
    }

    /// 一次装入一个模块：代码块放进 `tier` 段、数据块放进数据区，块之间可以互相引用。先全部分配好地址，再填重定位、
    /// 复制、刷指令缓存，最后发布（函数的入口槽改指新代码，旧版本转为 `NotEntrant`；同名数据对象改指新的）。
    /// 符号先找块内，再找本次装入的，再找缓存里已装的（函数取入口桩），最后经 `resolve` 找宿主进程里的（如 `dlsym`）。
    /// 出错时本次分配的都还回去，什么也不发布。返回各块的编号（代码块在前、数据块在后）
    pub fn install_module(&mut self, tier: CodeTier, code: &[CodeBlock], data: &[CodeBlock], resolve: &dyn Fn(&str) -> Option<u64>) -> Result<Vec<CodeId>, TargetError> {
        // 分配：（区，偏移，字节数）
        let mut placed: Vec<(Region, usize, usize)> = Vec::new();
        let mut ehs: Vec<Option<(usize, usize)>> = Vec::new();
        let r = self.place(tier, code, data, &mut placed, &mut ehs);
        let r = r.and_then(|()| self.fill(code, data, &placed, &ehs, resolve));
        let (bufs, eh_bufs) = match r {
            Ok(x) => x,
            Err(e) => {
                for &(region, at, size) in &placed {
                    self.segment(region).free(at, size);
                }
                for &(at, size) in ehs.iter().flatten() {
                    self.data.free(at, size);
                }
                return Err(e);
            }
        };
        let mut ids = Vec::with_capacity(placed.len());
        for (i, (&(region, at, size), bytes)) in placed.iter().zip(bufs).enumerate() {
            match region {
                Region::Code(_) => self.mem.write_code(at, &bytes),
                Region::Data => self.mem.write_data(at, &bytes),
            }
            let block = if i < code.len() { &code[i] } else { &data[i - code.len()] };
            let id = CodeId(self.entries.len() as u32);
            let base = self.base(region) + at as u64;
            for (name, off) in &block.symbols {
                match region {
                    Region::Code(_) => self.point(name, base + off, Some(id)),
                    Region::Data => {
                        self.objects.insert(name.clone(), (base + off, id));
                    }
                }
            }
            let eh = ehs.get(i).copied().flatten();
            self.entries.push(Entry { region, at, size, state: CodeState::Live, symbols: block.symbols.iter().map(|(n, _)| n.clone()).collect(), eh });
            ids.push(id);
        }
        for (&(at, _), bytes) in ehs.iter().flatten().zip(eh_bufs) {
            self.mem.write_data(at, &bytes);
        }
        Ok(ids)
    }

    /// 给本次装入的各块（与代码块的 `.eh_frame`）分配地址；函数先建好入口桩（槽还指着原处）
    fn place(&mut self, tier: CodeTier, code: &[CodeBlock], data: &[CodeBlock], placed: &mut Vec<(Region, usize, usize)>, ehs: &mut Vec<Option<(usize, usize)>>) -> Result<(), TargetError> {
        for b in code {
            let (at, size) = self.segment(Region::Code(tier)).alloc(b.bytes.len(), b.align.max(1) as usize).ok_or_else(|| TargetError::new(format!("JIT：{tier:?} 段放不下 {} 字节", b.bytes.len())))?;
            placed.push((Region::Code(tier), at, size));
            let eh = if b.eh_frame.is_empty() {
                None
            } else {
                Some(self.data.alloc(b.eh_frame.len(), 8).ok_or_else(|| TargetError::new("JIT：数据区放不下 .eh_frame"))?)
            };
            ehs.push(eh);
            for (name, _) in &b.symbols {
                self.slot(name)?;
            }
        }
        for b in data {
            let (at, size) = self.data.alloc(b.bytes.len(), b.align.max(1) as usize).ok_or_else(|| TargetError::new(format!("JIT：数据区放不下 {} 字节", b.bytes.len())))?;
            placed.push((Region::Data, at, size));
        }
        Ok(())
    }

    /// 填重定位：各块与 `.eh_frame` 的最终字节（代码块尾部补陷阱指令）
    fn fill(&mut self, code: &[CodeBlock], data: &[CodeBlock], placed: &[(Region, usize, usize)], ehs: &[Option<(usize, usize)>], resolve: &dyn Fn(&str) -> Option<u64>) -> Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), TargetError> {
        // 本次装入的符号：函数取入口桩，数据对象取地址
        let mut batch = HashMap::new();
        for (i, b) in code.iter().chain(data).enumerate() {
            let (region, at, _) = placed[i];
            for (name, off) in &b.symbols {
                let addr = match region {
                    Region::Code(_) => self.slots[name].stub,
                    Region::Data => self.base(region) + at as u64 + off,
                };
                batch.insert(name.clone(), addr);
            }
        }
        let mut bufs = Vec::with_capacity(placed.len());
        let mut eh_bufs = Vec::new();
        for (i, b) in code.iter().chain(data).enumerate() {
            let (region, at, size) = placed[i];
            let base = self.base(region) + at as u64;
            let mut bytes = b.bytes.clone();
            self.relocate(b, base, base, &b.relocs, &mut bytes, &batch, resolve)?;
            match region {
                Region::Code(_) => bytes.extend(self.host.trap(size - bytes.len())),
                Region::Data => bytes.resize(size, 0),
            }
            bufs.push(bytes);
            if let Some(&Some((eh_at, eh_size))) = ehs.get(i) {
                let mut eh = b.eh_frame.clone();
                self.relocate(b, base, self.mem.data_base() + eh_at as u64, &b.eh_relocs, &mut eh, &batch, resolve)?;
                eh.resize(eh_size, 0);
                eh_bufs.push(eh);
            }
        }
        Ok((bufs, eh_bufs))
    }

    /// 区的起点地址
    fn base(&self, r: Region) -> u64 {
        if r == Region::Data { self.mem.data_base() } else { self.mem.code_base() }
    }

    /// 块 `id` 的 `.eh_frame`（地址，字节数）
    pub fn eh_frame(&self, id: CodeId) -> Option<(u64, u64)> {
        let (at, size) = self.entries.get(id.0 as usize)?.eh?;
        Some((self.mem.data_base() + at as u64, size as u64))
    }

    /// 函数 `name` 的入口（入口桩；还没装或只 [`reserve`](CodeCache::reserve) 过的也给）
    pub fn function(&self, name: &str) -> Option<JitFn<'_>> {
        self.slots.get(name).map(|s| JitFn::new(s.stub))
    }

    /// 数据对象 `name` 的地址
    pub fn object(&self, name: &str) -> Option<u64> {
        self.objects.get(name).map(|&(a, _)| a)
    }

    /// 块 `id` 的状态
    pub fn state(&self, id: CodeId) -> Option<CodeState> {
        self.entries.get(id.0 as usize).map(|e| e.state)
    }

    /// 块 `id` 的地址与字节数
    pub fn range(&self, id: CodeId) -> Option<(u64, u64)> {
        let e = self.entries.get(id.0 as usize)?;
        Some((self.base(e.region) + e.at as u64, e.size as u64))
    }

    /// 块 `id` 不再接受新调用：它的函数中，入口槽还指向它的改指 `redirect`（新版本或解析 / 编译桩）
    pub fn not_entrant(&mut self, id: CodeId, redirect: u64) {
        let Some(e) = self.entries.get(id.0 as usize) else { return };
        if e.state != CodeState::Live {
            return;
        }
        for name in e.symbols.clone() {
            if self.slots.get(&name).is_some_and(|s| s.owner == Some(id)) {
                self.point(&name, redirect, None);
            }
        }
        self.entries[id.0 as usize].state = CodeState::NotEntrant;
    }

    /// 记一条依赖
    pub fn add_dependency(&mut self, d: Dependency) {
        self.deps.push(d);
    }

    /// 前提 `on` 变了：依赖它的代码全部转为 `NotEntrant`（入口槽改指 `redirect`）；返回受影响的块
    pub fn invalidate(&mut self, on: &DependsOn, redirect: u64) -> Vec<CodeId> {
        let hit: Vec<CodeId> = self.deps.iter().filter(|d| &d.on == on).map(|d| d.code).collect();
        for &id in &hit {
            self.not_entrant(id, redirect);
        }
        hit
    }

    /// 退役：调用方保证此后不会再有线程进入块 `id`；还指向它的入口槽改指陷阱，数据对象从符号表里去掉。
    /// 真正释放在 [`CodeCache::collect`]
    pub fn retire(&mut self, id: CodeId) {
        let Some(e) = self.entries.get(id.0 as usize) else { return };
        if matches!(e.state, CodeState::Retired | CodeState::Freed) {
            return;
        }
        let (region, symbols) = (e.region, e.symbols.clone());
        for name in symbols {
            match region {
                Region::Code(_) => {
                    if self.slots.get(&name).is_some_and(|s| s.owner == Some(id)) {
                        self.point(&name, self.trap, None);
                    }
                }
                Region::Data => {
                    if self.objects.get(&name).is_some_and(|&(_, o)| o == id) {
                        self.objects.remove(&name);
                    }
                }
            }
        }
        self.entries[id.0 as usize].state = CodeState::Retired;
    }

    /// 释放全部已退役的块：调用方保证没有线程还在执行它们（阶段 1：句柄 [`JitFn`] 借用缓存，`&mut self` 时都已放下）。
    /// 代码填成陷阱指令，还回空闲表；整段空了把物理页还给系统。返回释放的块，供调用方注销 `.eh_frame`、perf map
    pub fn collect(&mut self) -> Vec<Freed> {
        let mut freed = Vec::new();
        for i in 0..self.entries.len() {
            let e = &self.entries[i];
            if e.state != CodeState::Retired {
                continue;
            }
            let (region, at, size, eh) = (e.region, e.at, e.size, e.eh);
            let id = CodeId(i as u32);
            let (addr, len) = self.range(id).unwrap_or((0, 0));
            let eh_frame = self.eh_frame(id);
            if let Some((eh_at, eh_size)) = eh {
                self.mem.write_data(eh_at, &alloc::vec![0; eh_size]);
                self.data.free(eh_at, eh_size);
            }
            match region {
                Region::Code(_) => {
                    let trap = self.host.trap(size);
                    self.mem.write_code(at, &trap);
                }
                Region::Data => self.mem.write_data(at, &alloc::vec![0; size]),
            }
            if self.segment(region).free(at, size) {
                let (start, len) = self.segment(region).range();
                match region {
                    Region::Code(_) => self.mem.release_code(start, len, PAGE),
                    Region::Data => self.mem.release_data(start, len, PAGE),
                }
            }
            self.deps.retain(|d| d.code != id && d.on != DependsOn::Code(id));
            self.entries[i].state = CodeState::Freed;
            freed.push(Freed { id, addr, len, eh_frame });
        }
        freed
    }

    fn segment(&mut self, r: Region) -> &mut Segment {
        match r {
            Region::Code(CodeTier::Baseline) => &mut self.baseline,
            Region::Code(CodeTier::Optimized) => &mut self.optimized,
            Region::Data => &mut self.data,
        }
    }

    /// 函数 `name` 的入口桩地址：没有就在桩段里建一个（槽先指陷阱）
    fn slot(&mut self, name: &str) -> Result<u64, TargetError> {
        if let Some(s) = self.slots.get(name) {
            return Ok(s.stub);
        }
        let stub = self.new_stub(self.trap)?;
        self.slots.insert(String::from(name), Slot { stub, target: self.trap, owner: None });
        Ok(stub)
    }

    /// 在桩段里建一个跳到 `target` 的桩，返回地址
    fn new_stub(&mut self, target: u64) -> Result<u64, TargetError> {
        let (len, _) = self.host.stub_layout();
        let (at, _) = self.stubs.alloc(len, 16).ok_or_else(|| TargetError::new("JIT：桩段放不下"))?;
        let b = self.host.stub(target);
        self.mem.write_code(at, &b);
        Ok(self.mem.code_base() + at as u64)
    }

    /// 函数 `name` 的入口槽改指 `target`；原来指向的块（若还 `Live`）转为 `NotEntrant`
    fn point(&mut self, name: &str, target: u64, owner: Option<CodeId>) {
        let Some(s) = self.slots.get_mut(name) else { return };
        let old = core::mem::replace(&mut s.owner, owner);
        s.target = target;
        let at = (s.stub - self.mem.code_base()) as usize + self.host.stub_layout().1;
        self.mem.write_code(at, &target.to_le_bytes());
        if let Some(old) = old
            && Some(old) != owner
            && let Some(e) = self.entries.get_mut(old.0 as usize)
            && e.state == CodeState::Live
        {
            e.state = CodeState::NotEntrant;
        }
    }

    /// 符号的地址：块内 → 缓存里（函数取入口桩，数据对象取地址）→ 宿主进程；宿主里的函数被调用（`call`）时取跳板
    #[allow(clippy::too_many_arguments, reason = "块、块的地址、本次装入的符号与宿主查找各自独立")]
    fn lookup(&mut self, block: &CodeBlock, base: u64, name: &str, call: bool, batch: &HashMap<String, u64>, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<u64, TargetError> {
        if let Some((_, off)) = block.symbols.iter().chain(&block.locals).find(|(n, _)| n == name) {
            return Ok(base + off);
        }
        if let Some(&a) = batch.get(name) {
            return Ok(a);
        }
        if let Some(s) = self.slots.get(name) {
            return Ok(s.stub);
        }
        if let Some(&(a, _)) = self.objects.get(name) {
            return Ok(a);
        }
        let addr = resolve(name).ok_or_else(|| TargetError::new(format!("JIT：未定义的符号 `{name}`")))?;
        if !call {
            return Ok(addr);
        }
        if let Some(&t) = self.trampolines.get(name) {
            return Ok(t);
        }
        let t = self.new_stub(addr)?;
        self.trampolines.insert(String::from(name), t);
        Ok(t)
    }

    /// 符号 `name`（地址 `addr`）的 GOT 槽：没有就在数据区里建一个
    fn got_slot(&mut self, name: &str, addr: u64) -> Result<u64, TargetError> {
        if let Some(&g) = self.got.get(name) {
            return Ok(g);
        }
        let (at, _) = self.data.alloc(8, 8).ok_or_else(|| TargetError::new("JIT：数据区放不下 GOT 槽"))?;
        self.mem.write_data(at, &addr.to_le_bytes());
        let g = self.mem.data_base() + at as u64;
        self.got.insert(String::from(name), g);
        Ok(g)
    }

    /// 填 `relocs`：块装在 `base` 处，被改的内容（`bytes`，块内容或 `.eh_frame` 的副本）在 `at` 处。
    /// 先算配对的高位部分（RISC-V `pcrel_hi20`），低位部分按它指向的指令取值
    #[allow(clippy::too_many_arguments, reason = "块、两个地址、重定位、内容与两种符号来源各自独立")]
    fn relocate(&mut self, block: &CodeBlock, base: u64, at: u64, relocs: &[CodeReloc], bytes: &mut [u8], batch: &HashMap<String, u64>, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<(), TargetError> {
        let mut values = Vec::with_capacity(relocs.len());
        let mut hi = HashMap::new();
        for r in relocs {
            let lo = self.arch.is_lo_part(r.r_type);
            let call = self.arch.is_call(r.r_type);
            let symbol = self.lookup(block, base, &r.symbol, call, batch, resolve)?;
            let got_slot = if self.arch.uses_got(r.r_type) { self.got_slot(&r.symbol, symbol)? } else { 0 };
            let v = RelocValue { place: at + r.offset, symbol, addend: r.addend, got_slot, got: self.mem.data_base(), undefined_weak: false, hi: 0, tp: 0, relax: false };
            if !lo && let Some(h) = self.arch.hi_value(r.r_type, &v) {
                hi.insert(at + r.offset, h);
            }
            values.push((r, v, lo));
        }
        for (r, mut v, lo) in values {
            if lo {
                v.hi = *hi.get(&v.symbol).ok_or_else(|| TargetError::new(format!("JIT：`{}` 指向的不是配对的高位部分", r.symbol)))?;
            }
            self.arch.apply(r.r_type, &v, bytes, r.offset as usize).map_err(|e| TargetError::new(format!("JIT：偏移 {:#x}（符号 `{}`）：{e}", r.offset, r.symbol)))?;
        }
        Ok(())
    }
}

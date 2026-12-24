//! 代码缓存（SPEC 8.5.2）：分配、装入、失效、回收

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use std::collections::{HashMap, hash_map};

use functable::{Executor, MultiThreadExecutor, SingleThreadExecutor};

use super::exec_memory::{ExecMemory, WriteWindow};
use super::host::Host;
use super::names::Names;
use super::segment::Segment;
use super::symbols::{Found, Slot, Symbols};
use super::{CodeBlock, CodeId, CodeReloc, CodeState, CodeTier, Dependency, DependsOn, Exit, Freed, JitFn};
use crate::{Arch, LinkArch, RelocValue, TargetError};

/// 各区的缺省大小：桩 8MiB、基线 56MiB、优化 64MiB（合计 128MiB，都在 aarch64 `bl` 的 ±128MiB 内），数据 64MiB
const STUB: usize = 8 << 20;
const BASELINE: usize = 56 << 20;
const OPTIMIZED: usize = 64 << 20;
const DATA: usize = 64 << 20;
/// 数据区与代码区的最远距离（x86 rip 相对 ±2GiB，aarch64 `adrp` ±4GiB）
const REACH: u64 = 1 << 31;
/// 归还物理页的粒度（Apple Silicon 的页是 16KiB，4KiB 页的系统按 16KiB 还也对）
const PAGE: usize = 16 << 10;
/// GOT 槽占的字节数（分配器按 16 对齐）
const GOT_SLOT: usize = 16;
/// 一个并行任务至少处理这么多条重定位（再小，分派比活还贵）
const GRAIN: usize = 1024;

/// 代码缓存：由调用方持有（不是全局的，同一进程可以有多个）。
///
/// - 预留一大块连续地址，分成桩、基线、优化三段（[`CodeTier`]）；旁边一块数据区放数据对象与 GOT 槽。元数据在普通内存里。
/// - 装入（[`CodeCache::install_module`]）不用锁：分配与发布由持有 `&mut` 的线程做，查符号与填重定位（在普通内存里）按执行器并行。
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
    /// 函数、数据对象、跳板、GOT 槽各在哪
    table: Symbols,
    /// 前提 → 依赖它的块
    deps: HashMap<DependsOn, Vec<CodeId>>,
    /// 已退役、等着释放的块
    retired: Vec<CodeId>,
    /// 已分配、还没写进内存的桩：（在代码区里的偏移，目标）
    new_stubs: Vec<(usize, u64)>,
    /// 本次装入新建、要改值的 GOT 槽，装入成功才写
    new_got: Vec<NewGot>,
}

/// 装进来的一块
#[derive(Debug)]
struct Entry {
    region: Region,
    /// 在所在区里的偏移与占的字节数
    at: usize,
    size: usize,
    state: CodeState,
    /// 代码块定义的函数（入口槽的下标）
    functions: Vec<u32>,
    /// 数据块定义的数据对象
    objects: Vec<String>,
    /// `.eh_frame` 在数据区里的偏移与字节数
    eh: Option<(usize, usize)>,
    /// 出口编号 → 出口
    exits: HashMap<u32, Exit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
    Code(CodeTier),
    Data,
}

/// 要写的一个 GOT 槽
#[derive(Debug)]
struct NewGot {
    name: String,
    /// 槽在数据区里的偏移
    at: usize,
    value: u64,
    /// 本次新分配的（否则是改已有的槽）
    fresh: bool,
}

/// 给本次装入分配的空间
#[derive(Default)]
struct Placed {
    /// 各块（代码块在前）：（区，偏移，字节数）
    blocks: Vec<(Region, usize, usize)>,
    /// 各代码块的 `.eh_frame`：（偏移，字节数）
    ehs: Vec<Option<(usize, usize)>>,
    /// 各代码块的函数依次的入口槽下标
    functions: Vec<u32>,
}

/// 一次装入里的一段内容（块本身，或代码块的 `.eh_frame`）
struct Part<'b> {
    /// 属于第几块
    block: usize,
    bytes: &'b [u8],
    relocs: &'b [CodeReloc],
    /// 装到哪个地址
    at: u64,
    /// 占的字节数（含尾部填充）
    size: usize,
    /// 尾部填陷阱指令（代码），否则填 0
    code: bool,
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
            table: Symbols::default(),
            deps: HashMap::new(),
            retired: Vec::new(),
            new_stubs: Vec::new(),
            new_got: Vec::new(),
        };
        let (at, size) = c.stubs.alloc(16, 16).ok_or_else(|| TargetError::new("JIT：桩段放不下"))?;
        let mut trap = alloc::vec![0; size];
        c.host.fill_trap(&mut trap);
        c.mem.write_code(&WriteWindow::open(), at, &trap);
        c.mem.flush(at, size);
        c.trap = c.mem.code_base() + at as u64;
        Ok(c)
    }

    /// 只建函数 `name` 的入口桩、槽指向 `redirect`（懒编译：调用先进编译桩，编完 [`CodeCache::install`] 时槽改指真入口）；
    /// 返回桩地址。已有槽时把槽改指 `redirect`
    pub fn reserve(&mut self, name: &str, redirect: u64) -> Result<u64, TargetError> {
        let i = self.slot(name)?;
        let w = WriteWindow::open();
        self.write_stubs(&w);
        self.point(&w, i, redirect, None);
        Ok(self.table.slots[i as usize].stub)
    }

    /// 装入一块代码（同 [`CodeCache::install_module`] 只装一块，只用调用线程）
    pub fn install(&mut self, tier: CodeTier, block: &CodeBlock, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<CodeId, TargetError> {
        Ok(self.install_with(tier, core::slice::from_ref(block), &[], resolve, &SingleThreadExecutor)?[0])
    }

    /// 装入一块数据（同 [`CodeCache::install_module`] 只装一块数据）
    pub fn install_data(&mut self, block: &CodeBlock, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<CodeId, TargetError> {
        Ok(self.install_with(CodeTier::Baseline, &[], core::slice::from_ref(block), resolve, &SingleThreadExecutor)?[0])
    }

    /// 一次装入一个模块：代码块放进 `tier` 段、数据块放进数据区，块之间可以互相引用。先全部分配好地址，再（按 `exec`
    /// 并行）查符号、填重定位，然后复制、刷指令缓存，最后发布（函数的入口槽改指新代码，旧版本转为 `NotEntrant`；同名数据对象改指新的）。
    /// 符号先找块内，再找本次装入的，再找缓存里已装的（函数取入口桩），最后经 `resolve` 找宿主进程里的（如 `dlsym`；
    /// 只在调用线程上调，同一次装入里每个名字只问一次）。
    /// 出错时本次分配的都还回去，什么也不发布。返回各块的编号（代码块在前、数据块在后）
    pub fn install_module(&mut self, tier: CodeTier, code: &[CodeBlock], data: &[CodeBlock], resolve: &dyn Fn(&str) -> Option<u64>, exec: &MultiThreadExecutor) -> Result<Vec<CodeId>, TargetError> {
        self.install_with(tier, code, data, resolve, exec)
    }

    fn install_with(&mut self, tier: CodeTier, code: &[CodeBlock], data: &[CodeBlock], resolve: &dyn Fn(&str) -> Option<u64>, exec: &impl Executor) -> Result<Vec<CodeId>, TargetError> {
        let known = self.table.slots.len();
        let mut placed = Placed::default();
        let r = self.place(tier, code, data, &mut placed);
        let r = r.and_then(|()| self.fill(code, data, &placed, resolve, exec));
        let w = WriteWindow::open();
        // 出错时也写：跳板的表里已经有它们
        self.write_stubs(&w);
        let image = match r {
            Ok(x) => x,
            Err(e) => {
                self.roll_back(&placed, known);
                return Err(e);
            }
        };
        self.write_got();
        // 内容先全部写好、刷好，再发布
        let mut rest = image.as_slice();
        let mut dirty = Dirty::default();
        for (i, &(region, at, size)) in placed.blocks.iter().enumerate() {
            let (bytes, next) = rest.split_at(size);
            rest = next;
            match region {
                Region::Code(_) => {
                    self.mem.write_code(&w, at, bytes);
                    dirty.add(&self.mem, at, size);
                }
                Region::Data => self.mem.write_data(at, bytes),
            }
            if let Some(&Some((at, size))) = placed.ehs.get(i) {
                let (bytes, next) = rest.split_at(size);
                rest = next;
                self.mem.write_data(at, bytes);
            }
        }
        dirty.flush(&self.mem);
        let mut ids = Vec::with_capacity(placed.blocks.len());
        let mut functions = placed.functions.as_slice();
        for (i, (&(region, at, size), block)) in placed.blocks.iter().zip(code.iter().chain(data)).enumerate() {
            let id = CodeId(self.entries.len() as u32);
            let base = self.base(region) + at as u64;
            let mut e = Entry { region, at, size, state: CodeState::Live, functions: Vec::new(), objects: Vec::new(), eh: placed.ehs.get(i).copied().flatten(), exits: HashMap::new() };
            if region == Region::Data {
                for (name, off) in &block.symbols {
                    self.table.objects.insert(name.clone(), (base + off, id));
                    e.objects.push(name.clone());
                }
            } else {
                let (own, rest) = functions.split_at(block.symbols.len());
                functions = rest;
                for (&f, (_, off)) in own.iter().zip(&block.symbols) {
                    self.point(&w, f, base + off, Some(id));
                }
                e.functions = own.to_vec();
            }
            self.entries.push(e);
            ids.push(id);
        }
        Ok(ids)
    }

    /// 装入失败：分配的空间、新建的入口槽与 GOT 槽都还回去。`known` 是装入前的入口槽数
    fn roll_back(&mut self, placed: &Placed, known: usize) {
        for &(region, at, size) in &placed.blocks {
            self.segment(region).free(at, size);
        }
        for &(at, size) in placed.ehs.iter().flatten() {
            self.data.free(at, size);
        }
        for g in self.new_got.drain(..).filter(|g| g.fresh) {
            self.table.got.remove(&g.name);
            self.data.free(g.at, GOT_SLOT);
        }
        if self.table.slots.len() > known {
            self.table.functions.retain(|_, i| (*i as usize) < known);
            let (len, _) = self.host.stub_layout();
            for s in self.table.slots.drain(known..) {
                self.stubs.free((s.stub - self.mem.code_base()) as usize, len);
            }
        }
    }

    /// 给本次装入的各块（与代码块的 `.eh_frame`）分配地址；函数先建好入口桩（槽还指着原处）
    fn place(&mut self, tier: CodeTier, code: &[CodeBlock], data: &[CodeBlock], placed: &mut Placed) -> Result<(), TargetError> {
        let n = code.iter().map(|b| b.symbols.len()).sum();
        self.table.functions.reserve(n);
        self.table.slots.reserve(n);
        for b in code {
            let (at, size) = self.segment(Region::Code(tier)).alloc(b.bytes.len(), b.align.max(1) as usize).ok_or_else(|| TargetError::new(format!("JIT：{tier:?} 段放不下 {} 字节", b.bytes.len())))?;
            placed.blocks.push((Region::Code(tier), at, size));
            let eh = if b.eh_frame.is_empty() {
                None
            } else {
                Some(self.data.alloc(b.eh_frame.len(), 8).ok_or_else(|| TargetError::new("JIT：数据区放不下 .eh_frame"))?)
            };
            placed.ehs.push(eh);
            for (name, _) in &b.symbols {
                placed.functions.push(self.slot(name)?);
            }
        }
        for b in data {
            let (at, size) = self.data.alloc(b.bytes.len(), b.align.max(1) as usize).ok_or_else(|| TargetError::new(format!("JIT：数据区放不下 {} 字节", b.bytes.len())))?;
            placed.blocks.push((Region::Data, at, size));
        }
        Ok(())
    }

    /// 填重定位：各块（代码块后面紧跟它的 `.eh_frame`）的最终字节，依次接成一段
    fn fill(&mut self, code: &[CodeBlock], data: &[CodeBlock], placed: &Placed, resolve: &dyn Fn(&str) -> Option<u64>, exec: &impl Executor) -> Result<Vec<u8>, TargetError> {
        // 本次装入的数据对象（函数已经有入口桩，在 `slots` 里）
        let mut batch = HashMap::new();
        for (b, &(region, at, _)) in data.iter().zip(&placed.blocks[code.len()..]) {
            batch.extend(b.symbols.iter().map(|(name, off)| (name.as_str(), self.base(region) + at as u64 + off)));
        }
        // 各块定义的名字与装入地址
        let homes: Vec<(Names<'_>, u64)> = code.iter().chain(data).zip(&placed.blocks).map(|(b, &(region, at, _))| (Names::from(b), self.base(region) + at as u64)).collect();
        let mut parts = Vec::with_capacity(placed.blocks.len());
        for (i, b) in code.iter().chain(data).enumerate() {
            let (region, at, size) = placed.blocks[i];
            parts.push(Part { block: i, bytes: &b.bytes, relocs: &b.relocs, at: self.base(region) + at as u64, size, code: region != Region::Data });
            if let Some(&Some((at, size))) = placed.ehs.get(i) {
                parts.push(Part { block: i, bytes: &b.eh_frame, relocs: &b.eh_relocs, at: self.mem.data_base() + at as u64, size, code: false });
            }
        }

        // 查符号：只读，按重定位条数切开并行；一块很大时块内也切开
        let relocs: Vec<(usize, &CodeReloc)> = parts.iter().flat_map(|p| p.relocs.iter().map(|r| (p.block, r))).collect();
        let mut found = alloc::vec![Found::default(); relocs.len()];
        let (table, arch) = (&self.table, &self.arch);
        let look = |relocs: &[(usize, &CodeReloc)], found: &mut [Found]| {
            for (&(i, r), f) in relocs.iter().zip(found) {
                let (names, base) = &homes[i];
                *f = table.find(arch, names, *base, &batch, r);
            }
        };
        if exec.threads() > 1 && relocs.len() > GRAIN {
            exec.scope(|s| {
                for (r, f) in relocs.chunks(GRAIN).zip(found.chunks_mut(GRAIN)) {
                    let look = &look;
                    s.execute(move || look(r, f), None);
                }
            });
        } else {
            look(&relocs, &mut found);
        }
        // 剩下的要问宿主、建跳板或 GOT 槽：串行
        let mut host = HashMap::new();
        for (&(i, r), f) in relocs.iter().zip(&mut found) {
            let symbol = match f.symbol {
                Some(a) => a,
                None => self.host_symbol(r, &mut host, resolve)?,
            };
            f.symbol = Some(symbol);
            if f.got_slot == 0 && self.arch.uses_got(r.r_type) {
                f.got_slot = if f.local {
                    // 只在块内用的名字：带上块的编号，和别的块的同名符号分开
                    self.got_slot(&format!("\u{1}{}.{}", self.entries.len() + i, r.symbol), symbol)?
                } else {
                    self.got_slot(&r.symbol, symbol)?
                };
            }
        }

        // 复制、填重定位：各段互不相干，凑够条数的几段一个任务
        let mut image = alloc::vec![0; parts.iter().map(|p| p.size).sum()];
        let (arch, trap, got) = (&self.arch, self.host, self.mem.data_base());
        let write = |parts: &[Part<'_>], mut found: &[Found], mut out: &mut [u8]| -> Result<(), TargetError> {
            for p in parts {
                let (f, rest) = found.split_at(p.relocs.len());
                found = rest;
                let (bytes, rest) = core::mem::take(&mut out).split_at_mut(p.size);
                out = rest;
                let (bytes, tail) = bytes.split_at_mut(p.bytes.len());
                bytes.copy_from_slice(p.bytes);
                Self::relocate(arch, got, p, f, bytes)?;
                if p.code {
                    trap.fill_trap(tail);
                }
            }
            Ok(())
        };
        if exec.threads() > 1 && relocs.len() > GRAIN && parts.len() > 1 {
            let mut results = Vec::new();
            let mut tasks = Vec::new();
            let (mut parts, mut found, mut out) = (parts.as_slice(), found.as_slice(), image.as_mut_slice());
            while !parts.is_empty() {
                let (mut n, mut relocs, mut size) = (0, 0, 0);
                while n < parts.len() && relocs < GRAIN && n < GRAIN {
                    relocs += parts[n].relocs.len();
                    size += parts[n].size;
                    n += 1;
                }
                let (p, f, o);
                (p, parts) = parts.split_at(n);
                (f, found) = found.split_at(relocs);
                (o, out) = core::mem::take(&mut out).split_at_mut(size);
                tasks.push((p, f, o));
                results.push(Ok(()));
            }
            exec.scope(|s| {
                for ((p, f, o), r) in tasks.into_iter().zip(&mut results) {
                    let write = &write;
                    s.execute(move || *r = write(p, f, o), None);
                }
            });
            results.into_iter().collect::<Result<(), TargetError>>()?;
        } else {
            write(&parts, &found, &mut image)?;
        }
        Ok(image)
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
        self.table.stub(name).map(JitFn::new)
    }

    /// 数据对象 `name` 的地址
    pub fn object(&self, name: &str) -> Option<u64> {
        self.table.objects.get(name).map(|&(a, _)| a)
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
        let w = WriteWindow::open();
        for f in e.functions.clone() {
            if self.table.slots[f as usize].owner == Some(id) {
                self.point(&w, f, redirect, None);
            }
        }
        self.entries[id.0 as usize].state = CodeState::NotEntrant;
    }

    /// 给代码块 `id` 的出口表加一个出口。编号在这块里已有、或 `id` 不是还没释放的代码块时报错，表不变
    pub fn add_exit(&mut self, id: CodeId, exit: Exit) -> Result<(), TargetError> {
        let e = self.entries.get_mut(id.0 as usize).filter(|e| e.region != Region::Data && e.state != CodeState::Freed);
        let e = e.ok_or_else(|| TargetError::new(format!("JIT：{id:?} 不是装着的代码块，不能加出口")))?;
        match e.exits.entry(exit.number) {
            hash_map::Entry::Occupied(_) => Err(TargetError::new(format!("JIT：{id:?} 已有编号为 {} 的出口", exit.number))),
            hash_map::Entry::Vacant(v) => {
                v.insert(exit);
                Ok(())
            }
        }
    }

    /// 代码块 `id` 的 `number` 号出口。块释放前都查得到：失效、退役的代码可能还在跑，也会从出口出来
    pub fn exit(&self, id: CodeId, number: u32) -> Option<&Exit> {
        self.entries.get(id.0 as usize)?.exits.get(&number)
    }

    /// 记一条依赖。只管此后的失效：在别处编译的代码，装入前由使用者确认前提仍成立
    pub fn add_dependency(&mut self, d: Dependency) {
        self.deps.entry(d.on).or_default().push(d.code);
    }

    /// 前提 `on` 变了：依赖它的代码全部转为 `NotEntrant`（入口槽改指 `redirect`）；返回受影响的块
    pub fn invalidate(&mut self, on: &DependsOn, redirect: u64) -> Vec<CodeId> {
        let hit = self.deps.get(on).cloned().unwrap_or_default();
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
        let (functions, objects) = (e.functions.clone(), e.objects.clone());
        let w = WriteWindow::open();
        for f in functions {
            if self.table.slots[f as usize].owner == Some(id) {
                self.point(&w, f, self.trap, None);
            }
        }
        for name in objects {
            if self.table.objects.get(&name).is_some_and(|&(_, o)| o == id) {
                self.table.objects.remove(&name);
            }
        }
        self.entries[id.0 as usize].state = CodeState::Retired;
        self.retired.push(id);
    }

    /// 释放全部已退役的块：调用方保证没有线程还在执行它们（阶段 1：句柄 [`JitFn`] 借用缓存，`&mut self` 时都已放下）。
    /// 代码填成陷阱指令，还回空闲表；整段空了把物理页还给系统。返回释放的块，供调用方注销 `.eh_frame`、perf map
    pub fn collect(&mut self) -> Vec<Freed> {
        let mut retired = core::mem::take(&mut self.retired);
        retired.sort_unstable();
        let mut freed = Vec::with_capacity(retired.len());
        let w = WriteWindow::open();
        let mut dirty = Dirty::default();
        for id in retired {
            let i = id.0 as usize;
            let (region, at, size, eh) = (self.entries[i].region, self.entries[i].at, self.entries[i].size, self.entries[i].eh);
            let (addr, len) = self.range(id).unwrap_or((0, 0));
            let eh_frame = self.eh_frame(id);
            if let Some((eh_at, eh_size)) = eh {
                self.mem.write_data(eh_at, &alloc::vec![0; eh_size]);
                self.data.free(eh_at, eh_size);
            }
            let mut fill = alloc::vec![0; size];
            match region {
                Region::Code(_) => {
                    self.host.fill_trap(&mut fill);
                    self.mem.write_code(&w, at, &fill);
                    dirty.add(&self.mem, at, size);
                }
                Region::Data => self.mem.write_data(at, &fill),
            }
            if self.segment(region).free(at, size) {
                let (start, len) = self.segment(region).range();
                match region {
                    Region::Code(_) => {
                        dirty.flush(&self.mem);
                        self.mem.release_code(start, len, PAGE);
                    }
                    Region::Data => self.mem.release_data(start, len, PAGE),
                }
            }
            let e = &mut self.entries[i];
            e.state = CodeState::Freed;
            e.functions = Vec::new();
            e.objects = Vec::new();
            e.exits = HashMap::new();
            freed.push(Freed { id, addr, len, eh_frame });
        }
        dirty.flush(&self.mem);
        if !freed.is_empty() {
            let entries = &self.entries;
            let gone = |id: &CodeId| entries.get(id.0 as usize).is_some_and(|e| e.state == CodeState::Freed);
            self.deps.retain(|on, codes| {
                codes.retain(|c| !gone(c));
                !codes.is_empty() && !matches!(on, DependsOn::Code(c) if gone(c))
            });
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

    /// 函数 `name` 的入口槽下标：没有就在桩段里建一个（槽先指陷阱）
    fn slot(&mut self, name: &str) -> Result<u32, TargetError> {
        if let Some(&i) = self.table.functions.get(name) {
            return Ok(i);
        }
        let stub = self.new_stub(self.trap)?;
        let i = self.table.slots.len() as u32;
        self.table.functions.insert(String::from(name), i);
        self.table.slots.push(Slot { stub, owner: None });
        Ok(i)
    }

    /// 在桩段里分配一个跳到 `target` 的桩，返回地址；内容等 [`write_stubs`](Self::write_stubs) 一起写
    fn new_stub(&mut self, target: u64) -> Result<u64, TargetError> {
        let (len, _) = self.host.stub_layout();
        let (at, _) = self.stubs.alloc(len, 16).ok_or_else(|| TargetError::new("JIT：桩段放不下"))?;
        self.new_stubs.push((at, target));
        Ok(self.mem.code_base() + at as u64)
    }

    /// 把新分配的桩写进内存
    fn write_stubs(&mut self, w: &WriteWindow) {
        let mut dirty = Dirty::default();
        // 一次装入的桩多半相邻：连着的拼好一起写
        let mut run = Vec::new();
        let mut start = 0;
        for (at, target) in self.new_stubs.drain(..) {
            if at != start + run.len() {
                self.mem.write_code(w, start, &run);
                dirty.add(&self.mem, start, run.len());
                run.clear();
                start = at;
            }
            self.host.stub(target, &mut run);
        }
        self.mem.write_code(w, start, &run);
        dirty.add(&self.mem, start, run.len());
        dirty.flush(&self.mem);
    }

    /// 第 `slot` 个入口槽改指 `target`；原来指向的块（若还 `Live`）转为 `NotEntrant`。槽是桩里的数据，不用刷指令缓存
    fn point(&mut self, w: &WriteWindow, slot: u32, target: u64, owner: Option<CodeId>) {
        let s = &mut self.table.slots[slot as usize];
        let old = core::mem::replace(&mut s.owner, owner);
        let at = (s.stub - self.mem.code_base()) as usize + self.host.stub_layout().1;
        self.mem.write_code(w, at, &target.to_le_bytes());
        if let Some(old) = old
            && Some(old) != owner
            && let Some(e) = self.entries.get_mut(old.0 as usize)
            && e.state == CodeState::Live
        {
            e.state = CodeState::NotEntrant;
        }
    }

    /// 宿主进程里的符号（`host` 是本次装入问过的）；函数被调用时取跳板
    fn host_symbol<'r>(&mut self, r: &'r CodeReloc, host: &mut HashMap<&'r str, u64>, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<u64, TargetError> {
        let name = r.symbol.as_str();
        let call = self.arch.is_call(r.r_type);
        if call && let Some(&t) = self.table.trampolines.get(name) {
            return Ok(t);
        }
        let addr = match host.get(name) {
            Some(&a) => a,
            None => {
                let a = resolve(name).ok_or_else(|| TargetError::new(format!("JIT：未定义的符号 `{name}`")))?;
                host.insert(name, a);
                a
            }
        };
        if !call {
            return Ok(addr);
        }
        let t = self.new_stub(addr)?;
        self.table.trampolines.insert(String::from(name), t);
        Ok(t)
    }

    /// 符号 `name`（地址 `addr`）的 GOT 槽：没有就在数据区里建一个，值过时了就改；内容等 [`write_got`](Self::write_got) 一起写
    fn got_slot(&mut self, name: &str, addr: u64) -> Result<u64, TargetError> {
        let base = self.mem.data_base();
        let (slot, fresh) = match self.table.got.get(name) {
            Some(&(slot, value)) if value == addr => return Ok(slot),
            Some(&(slot, _)) => (slot, false),
            None => {
                let (at, _) = self.data.alloc(GOT_SLOT, 8).ok_or_else(|| TargetError::new("JIT：数据区放不下 GOT 槽"))?;
                let slot = base + at as u64;
                self.table.got.insert(String::from(name), (slot, addr));
                (slot, true)
            }
        };
        self.new_got.push(NewGot { name: String::from(name), at: (slot - base) as usize, value: addr, fresh });
        Ok(slot)
    }

    /// 把新建的、改了值的 GOT 槽写进内存
    fn write_got(&mut self) {
        for g in self.new_got.drain(..) {
            self.mem.write_data(g.at, &g.value.to_le_bytes());
            if let Some((_, value)) = self.table.got.get_mut(&g.name) {
                *value = g.value;
            }
        }
    }

    /// 填一段的重定位（`bytes` 是它的内容）。先算配对的高位部分（RISC-V `pcrel_hi20`），低位部分按它指向的指令取值
    fn relocate(arch: &A, got: u64, p: &Part<'_>, found: &[Found], bytes: &mut [u8]) -> Result<(), TargetError> {
        let site = |r: &CodeReloc, f: &Found| RelocValue { place: p.at + r.offset, symbol: f.symbol.unwrap_or(0), addend: r.addend, got_slot: f.got_slot, got, undefined_weak: false, hi: 0, tp: 0, relax: false };
        let mut hi = HashMap::new();
        if p.relocs.iter().any(|r| arch.is_lo_part(r.r_type)) {
            for (r, f) in p.relocs.iter().zip(found) {
                if !arch.is_lo_part(r.r_type) && let Some(h) = arch.hi_value(r.r_type, &site(r, f)) {
                    hi.insert(p.at + r.offset, h);
                }
            }
        }
        for (r, f) in p.relocs.iter().zip(found) {
            let mut v = site(r, f);
            if arch.is_lo_part(r.r_type) {
                v.hi = *hi.get(&v.symbol).ok_or_else(|| TargetError::new(format!("JIT：`{}` 指向的不是配对的高位部分", r.symbol)))?;
            }
            arch.apply(r.r_type, &v, bytes, r.offset as usize).map_err(|e| TargetError::new(format!("JIT：偏移 {:#x}（符号 `{}`）：{e}", r.offset, r.symbol)))?;
        }
        Ok(())
    }
}

/// 写过、还没刷指令缓存的一段：相邻的并在一起刷
#[derive(Default)]
struct Dirty {
    start: usize,
    end: usize,
}

impl Dirty {
    fn add(&mut self, mem: &ExecMemory, at: usize, len: usize) {
        if at != self.end {
            self.flush(mem);
            self.start = at;
        }
        self.end = at + len;
    }

    fn flush(&mut self, mem: &ExecMemory) {
        if self.end > self.start {
            mem.flush(self.start, self.end - self.start);
        }
        self.start = self.end;
    }
}

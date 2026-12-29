//! 静态链接器：把目标文件（[`Object`] 或 ELF `.o`）与 ar 静态库链接成静态的 ELF 可执行文件（`ET_EXEC`，不做 PIE、不做动态链接）。
//!
//! 1. 解析符号（同 lld）：输入按给出的次序处理，每个文件先登记它的定义、再处理它的引用；静态库的成员先登记它定义的符号（懒符号），某个符号已被强引用而未定义就立刻
//!    载入那个成员；之后的目标文件或载入的成员强引用到懒符号，也立刻载入（深度优先，所以库可以在引用者之前）。
//!    文件的先后就是载入的先后（决定节的排列）。强定义覆盖弱定义与 COMMON；两个强定义报错；未定义的弱符号为 0。
//!    同签名的 COMDAT 节组只保留先载入的一个，其余组的成员节丢弃，定义在其中的符号当作引用。
//! 2. 合并节：只要有 `SHF_ALLOC` 的节（调试信息等丢弃）。按名字归并（`.text.*` → `.text` 等），按权限分三个段：
//!    只读（含文件头与程序头）、可执行、可写（`.bss` 等放最后）。COMMON 符号放进 `.bss`；GOT 重定位用到的符号各占 `.got` 一槽，
//!    槽里是符号的绝对地址（`.got` 开头的保留槽、x86 的 `.got.plt` 同 lld；x86-64 GOTPCRELX 与 aarch64 ADRP 的松弛见
//!    `got_relax.rs` / `adrp_relax.rs`）。输出节的标志取各输入节的按位或，可执行节的空隙填 [`LinkArch::trap_fill`]。
//!    RISC-V 的 `.riscv.attributes` 同 lld 合并（`riscv_attrs.rs`）。线程局部的 `.tdata` / `.tbss` 放在可写段最前，`.tbss` 不占后面节的
//!    地址，另有 `PT_TLS`；TLS 重定位同 lld 在静态可执行文件里松弛成 Local Exec（见 [`LinkArch::tp_offset`] / [`LinkArch::tls_got`] /
//!    [`LinkArch::skips_next`]）。可合并的节（`SHF_MERGE`、没有重定位）按条目切开（定长常量按
//!    `entsize`，字符串到 NUL 为止），同一输出节里相同的条目只放一份（同 lld 的 `MergeInputSection`，不做字符串尾部合并）；
//!    节里的符号、指向节的重定位（节 + 加数）按条目换算。`.eh_frame` 同 lld 按记录合并：内容相同（没有重定位）的 CIE
//!    只留一份，各 FDE 跟在它的 CIE 后面（FDE 里指向 CIE 的偏移改写），函数所在节被丢弃的 FDE、输入里的零长度记录不要，
//!    整个节末尾补一个零长度记录。
//! 3. 定地址：段按页对齐（虚拟地址与文件偏移同余）；补上链接器提供的符号（`__init_array_start`、`_GLOBAL_OFFSET_TABLE_`、
//!    `__global_pointer$`、`_end` 等，只在被引用而又没有定义时）。
//! 4. 套用重定位（[`LinkArch::apply`]），写出：文件头、程序头（三个 `PT_LOAD`、`PT_TLS` 与 `PT_GNU_STACK`）、各节（节头表按输出次序）、
//!    `.symtab`、节头表。

use functable::{Executor, MultiThreadExecutor};
use crate::Arch;
use std::collections::{HashMap, HashSet};

use super::LinkArch;
use super::arch::{RelocValue, TlsBlock, TlsGot};
use super::input::archive_members;
use super::script::{LExpr, Script};
use crate::elf::{SHF_ALLOC, SHF_TLS, SHN_ABS, SHN_COMMON, SHT_NOBITS, STB_GLOBAL, STB_LOCAL, STB_WEAK, STT_SECTION, STT_TLS};
use crate::{ElfFile, ElfRel as Rel, Memory, Object, Target, TargetEmitter, TargetError};

const SHF_WRITE: u64 = 0x1;
const SHF_EXECINSTR: u64 = 0x4;
const SHF_MERGE: u64 = 0x10;
const SHF_STRINGS: u64 = 0x20;
/// 输出节的标志：各输入节的按位或（同 lld 的 `commitSection`），不含 `SHF_INFO_LINK`、`SHF_GROUP`、`SHF_COMPRESSED`
const OUT_FLAGS: u64 = !(0x40 | 0x200 | 0x800);
const SHT_PROGBITS: u32 = 1;
const SHT_SYMTAB: u32 = 2;
const SHT_STRTAB: u32 = 3;
const PT_TLS: u32 = 7;
/// TLSDESC 的 LD 序列引用的符号：线程指针偏移为 0（lld 的 `ctx.sym.tlsModuleBase`）
const TLS_MODULE_BASE: &str = "_TLS_MODULE_BASE_";
/// 并行写节内容时每份至少这么多字节：再小，分派的开销就比活还大
const MIN_SHARE: u64 = 64 << 10;

/// 读一个输入目标文件：必须是小端、`ET_REL`、机器号 `machine`、位宽 `class64`
fn input_object(name: &str, bytes: Vec<u8>, machine: u16, class64: bool) -> Result<ElfFile, TargetError> {
    let f = ElfFile::parse(name, bytes)?;
    let h = f.header();
    let why = if h.class64 != class64 || h.big_endian {
        "位宽或字节序与目标不符（只支持小端）"
    } else if h.kind != 1 {
        "不是可重定位目标文件（ET_REL）"
    } else if h.machine != machine {
        "机器号与目标不符"
    } else {
        return Ok(f);
    };
    Err(TargetError::new(format!("{name}：{why}")))
}

/// 静态链接器：保存一种架构与全部输入
pub struct Linker<A: LinkArch = Arch> {
    arch: A,
    /// 输入，按给出的次序
    inputs: Vec<Input>,
    /// 入口符号：明确给的 > 脚本的 `ENTRY` > `_start`
    entry: Option<String>,
    base: Option<u64>,
    script: Option<Script>,
    /// 链接松弛（缺省开，同 lld；关了 RISC-V 的 `R_RISCV_ALIGN` 仍要处理）
    relax: bool,
}

/// 一个输入：目标文件，或静态库的各成员
enum Input {
    Object(ElfFile),
    Archive(Vec<ElfFile>),
}

/// 全局符号的定义
#[derive(Debug, Clone, Copy)]
enum Def {
    /// 第 `file` 个已载入文件的第 `sym` 个符号
    Sym { file: usize, sym: usize, weak: bool },
    /// COMMON：大小、对齐
    Common { size: u64, align: u64 },
}

/// [`Session::got_plan`] 的结果：各符号的槽号，`.got` / `.got.plt` 要不要、多大
struct GotPlan {
    slots: HashMap<Slot, usize>,
    got: Option<u64>,
    got_plt: Option<u64>,
}

/// `.got.plt` 的头（lld 的 `gotPltHeaderEntriesNum`；静态链接没有 PLT 槽）
const GOT_PLT_HEADER: u64 = 3;

/// GOT 槽的主人；次序同 lld 的 postScanRelocations：全局符号按符号表次序，再各文件的局部符号
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum GotKey {
    /// 全局名字的编号
    Global(u32),
    /// （文件, 符号下标）
    Local(usize, u32),
}

/// 一个 GOT 项：主人与种类（`None` 为符号地址，否则 TLS 的项；同一主人按 lld 的次序：地址、GD、IE）
type Slot = (GotKey, Option<TlsGot>);

/// 一个输出节
#[derive(Debug)]
struct OutSec {
    name: String,
    kind: u32,
    flags: u64,
    align: u64,
    size: u64,
    /// 文件里不占字节（只在可写段末尾）
    nobits: bool,
    addr: u64,
    offset: u64,
    /// 0 只读、1 可执行、2 可写
    seg: usize,
    /// `sh_entsize`：各输入节相同就取它，否则 0（同 lld 的 `commitSection`）；还没有输入节为 `None`
    entsize: Option<u64>,
}

impl OutSec {
    fn new(name: &str, kind: u32, flags: u64) -> Self {
        let seg = if flags & SHF_EXECINSTR != 0 {
            1
        } else if flags & SHF_WRITE != 0 {
            2
        } else {
            0
        };
        Self { name: name.into(), kind, flags, align: 1, size: 0, nobits: kind == SHT_NOBITS && seg == 2, addr: 0, offset: 0, seg, entsize: None }
    }

    /// 段内的先后
    fn rank(&self) -> u32 {
        let n = self.name.as_str();
        match self.seg {
            0 => u32::from(n != ".rodata"),
            1 => match n {
                ".init" => 0,
                ".text" => 1,
                ".fini" => 2,
                _ => 3,
            },
            // 线程局部的在最前（同 lld 的 RF_NOT_TLS），`.tbss` 不占后面节的地址
            _ if self.flags & SHF_TLS != 0 => u32::from(self.nobits),
            _ => match (n, self.nobits) {
                (".preinit_array", _) => 2,
                (".init_array", _) => 3,
                (".fini_array", _) => 4,
                (".data.rel.ro", _) => 5,
                (".got", _) => 6,
                (".data", _) => 7,
                (".sdata", _) => 8,
                (_, false) => 9,
                (".sbss", true) => 10,
                (".bss", true) => 11,
                (_, true) => 12,
            },
        }
    }
}

/// `.riscv.attributes` 输出节（不分配地址，放在文件偏移 `off` 处，内容 `bytes`）与指向它的 `PT_RISCV_ATTRIBUTES`
fn attributes_out(outs: &mut Vec<OutSec>, fills: &mut Vec<(usize, u64, Vec<u8>)>, off: u64, bytes: Vec<u8>) -> Seg {
    let size = bytes.len() as u64;
    outs.push(OutSec { offset: off, size, entsize: Some(0), ..OutSec::new(".riscv.attributes", riscv_attrs::SHT_RISCV_ATTRIBUTES, 0) });
    fills.push((outs.len() - 1, 0, bytes));
    Seg { kind: riscv_attrs::SHT_RISCV_ATTRIBUTES, off, addr: 0, paddr: 0, filesz: size, memsz: size, flags: 4, align: 1 }
}

/// 输入节按什么类型并进输出节：`.eh_frame` 同 lld 并成 `SHT_PROGBITS` 的合成节（llc 在 x86-64 上给 `SHT_X86_64_UNWIND`）
fn input_kind(s: &crate::ElfSection) -> u32 {
    if s.name == ".eh_frame" { SHT_PROGBITS } else { s.kind }
}

/// `PT_TLS`（同 lld 的 `setPhdrs`）：线程局部的输出节从第一个到最后一个
fn tls_segment(outs: &[OutSec]) -> Option<Seg> {
    let mut tls: Vec<&OutSec> = outs.iter().filter(|s| s.flags & SHF_ALLOC != 0 && s.flags & SHF_TLS != 0).collect();
    tls.sort_by_key(|s| s.addr);
    let (first, last) = (*tls.first()?, *tls.last()?);
    let filesz = last.offset - first.offset + if last.nobits { 0 } else { last.size };
    let align = tls.iter().map(|s| s.align).max().unwrap_or(1);
    Some(Seg { kind: PT_TLS, off: first.offset, addr: first.addr, paddr: first.addr, filesz, memsz: last.addr + last.size - first.addr, flags: 4, align })
}

/// 输入节归入哪个输出节
fn out_name(name: &str) -> &str {
    let prefixed = |p: &str| name == p || name.starts_with(&format!("{p}."));
    for p in [".text", ".rodata", ".data.rel.ro", ".data", ".bss", ".tdata", ".tbss", ".sdata", ".sbss", ".init_array", ".fini_array", ".preinit_array"] {
        if prefixed(p) {
            return p;
        }
    }
    if prefixed(".srodata") {
        return ".rodata";
    }
    name
}

/// 输出的一个节头
struct Shdr {
    name: u64,
    kind: u32,
    flags: u64,
    addr: u64,
    offset: u64,
    size: u64,
    link: u32,
    info: u32,
    align: u64,
    entsize: u64,
}

impl Shdr {
    fn new(name: u64, kind: u32, offset: u64, size: u64) -> Self {
        Self { name, kind, flags: 0, addr: 0, offset, size, link: 0, info: 0, align: 1, entsize: 0 }
    }
}

mod adrp_relax;
mod got_relax;
mod relax;
mod riscv_attrs;
mod scripted;

use adrp_relax::{AdrpRelax, Item};
use got_relax::apply_got_relax;
use relax::RelaxAux;
pub(super) use relax::{R_RISCV_TLSDESC_HI20_GONE, R_RISCV_X0REL_I, R_RISCV_X0REL_S};

fn le(b: &mut Vec<u8>, v: u64, n: usize) {
    b.extend_from_slice(&v.to_le_bytes()[..n]);
}

impl Linker {
    /// 链接到本 crate 的架构 `arch`；入口缺省为 `_start`
    pub fn new(arch: impl Into<Arch>) -> Self {
        Self::for_arch(arch.into())
    }
}

impl<A: LinkArch> Linker<A> {
    /// 链接到架构 `arch`（可以是外部 crate 实现 [`LinkArch`] 的类型）；入口缺省为 `_start`
    pub fn for_arch(arch: A) -> Self {
        Self { arch, inputs: Vec::new(), entry: None, base: None, script: None, relax: true }
    }

    /// 加一个本仓库的目标文件（按同一架构写成 ELF 再读入）
    pub fn add_object(&mut self, name: &str, obj: &Object) -> Result<&mut Self, TargetError> {
        let mut buf = Memory::new();
        crate::elf::write_object(&self.arch, obj, &mut buf)?;
        self.add_elf(name, buf.into_bytes())
    }

    /// 加一个 ELF 可重定位目标文件
    pub fn add_elf(&mut self, name: &str, bytes: Vec<u8>) -> Result<&mut Self, TargetError> {
        let f = input_object(name, bytes, self.arch.machine(), self.arch.class64())?;
        self.inputs.push(Input::Object(f));
        Ok(self)
    }

    /// 加一个 ar 静态库（成员按需载入）
    pub fn add_archive(&mut self, name: &str, bytes: &[u8]) -> Result<&mut Self, TargetError> {
        let (m, c64) = (self.arch.machine(), self.arch.class64());
        let members = archive_members(name, bytes)?.into_iter().map(|(n, b)| input_object(&n, b, m, c64)).collect::<Result<_, _>>()?;
        self.inputs.push(Input::Archive(members));
        Ok(self)
    }

    /// 入口符号
    pub fn entry(&mut self, name: &str) -> &mut Self {
        self.entry = Some(name.into());
        self
    }

    /// 链接脚本（GNU ld / lld 的子集，见 `script.rs`）：输出节、地址、符号赋值按脚本排，脚本没提到的节按名字归并后
    /// 同 lld 插到最相近的输出节旁；给了脚本时装载地址（[`Self::base_address`]）不起作用
    pub fn script(&mut self, text: &str) -> Result<&mut Self, TargetError> {
        self.script = Some(Script::try_from(text)?);
        Ok(self)
    }

    /// 装载地址（缺省 [`LinkArch::base_address`]）
    pub fn base_address(&mut self, addr: u64) -> &mut Self {
        self.base = Some(addr);
        self
    }

    /// 开 / 关链接松弛（ld.lld 的 `--relax` / `--no-relax`，缺省开）
    pub fn relax(&mut self, on: bool) -> &mut Self {
        self.relax = on;
        self
    }

}

impl<A: LinkArch> Target for Linker<A> {
    /// 链接，写出可执行文件（输入先经 [`Linker::add_object`] / [`Linker::add_elf`] / [`Linker::add_archive`] 给；节的内容按输入节并行写）
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError> {
        let mut s = Session {
            arch: &self.arch,
            files: Vec::new(),
            file_ids: Vec::new(),
            syms: Vec::new(),
            ids: HashMap::new(),
            comdats: HashSet::new(),
            discarded: HashSet::new(),
            relax: self.relax,
            relaxed: HashMap::new(),
            archives: Vec::new(),
            extracted: HashSet::new(),
        };
        s.resolve(&self.inputs)?;
        let layout = |s: &Session<'_, A>| match &self.script {
            Some(script) => s.layout_script(script),
            None => s.layout(self.base.unwrap_or_else(|| self.arch.base_address())),
        };
        // 定地址与松弛交替，直到节的大小不再变（同 lld 的 finalizeAddressDependentContent，30 轮不收敛报错）
        let mut pass = 0;
        let image = loop {
            let image = layout(&s)?;
            if !s.relax_once(&image, pass)? {
                break image;
            }
            pass += 1;
            if pass >= 30 {
                return Err(TargetError::new("链接松弛 30 轮仍不收敛"));
            }
        };
        s.finalize_relax();
        let script_entry = self.script.as_ref().and_then(|sc| match &sc.entry {
            Some(LExpr::Sym(n)) => Some(n.as_str()),
            _ => None,
        });
        let name = self.entry.as_deref().or(script_entry).unwrap_or("_start");
        let entry = s.address_of(&image, name).ok_or_else(|| TargetError::new(format!("没有入口符号 `{name}`")))?;
        s.write(&image, entry, out, exec)?;
        out.flush()?;
        Ok(())
    }
}

/// 一次链接的状态
struct Session<'l, A> {
    arch: &'l A,
    files: Vec<&'l ElfFile>,
    /// 各文件的每个符号是哪个全局名字（编号）；局部的、没有名字的为 [`NO_ID`]
    file_ids: Vec<Vec<u32>>,
    /// 全局名字，按第一次出现的次序编号（lld 的符号表次序，GOT 槽按它排）
    syms: Vec<GlobalSym<'l>>,
    /// 名字 → 编号
    ids: HashMap<&'l str, u32>,
    /// 已保留的 COMDAT 节组签名
    comdats: HashSet<String>,
    /// 丢弃的节（重复的 COMDAT 节组成员）
    discarded: HashSet<(usize, usize)>,
    relax: bool,
    /// 松弛过的输入节
    relaxed: HashMap<(usize, usize), RelaxAux>,
    /// 已登记的静态库、已载入的成员
    archives: Vec<&'l [ElfFile]>,
    extracted: HashSet<(usize, usize)>,
}

/// 不是全局名字的符号的编号
const NO_ID: u32 = u32::MAX;

/// 一个全局名字
struct GlobalSym<'l> {
    name: &'l str,
    def: Option<Def>,
    /// 被引用：有没有强引用、第一个引用它的文件
    refer: Option<(bool, usize)>,
    /// 懒符号：（库, 成员），先登记的为准
    lazy: Option<(usize, usize)>,
}

/// 定好地址的全局符号
#[derive(Debug, Clone, Copy)]
struct SymAddr {
    addr: u64,
    /// 所在的输出节（`None` 为绝对）
    out: Option<usize>,
    /// `STT_*`
    kind: u8,
    size: u64,
}

impl SymAddr {
    /// 绝对符号
    fn absolute(addr: u64) -> Self {
        Self { addr, out: None, kind: 0, size: 0 }
    }
}

/// 套重定位时各处都一样的东西：映像与其中常用的地址
struct Addrs<'i> {
    img: &'i Image,
    /// `.got` 与 `_GLOBAL_OFFSET_TABLE_`
    got: u64,
    got_sym: u64,
    tls: TlsBlock,
    /// 字长（字节）
    word: usize,
}

/// 定好地址的映像
struct Image {
    outs: Vec<OutSec>,
    /// 输出次序（节头表按它排，同 lld；`.tbss` 的地址可能在它后面的节之后）
    order: Vec<usize>,
    /// （文件, 节）→（输出节, 偏移）
    place: HashMap<(usize, usize), (usize, u64)>,
    /// 各全局名字的地址（含链接器提供的），按编号；没有定义为 `None`
    globals: Vec<Option<SymAddr>>,
    /// 只有脚本定义、输入里没出现过的名字
    extra: Vec<(String, SymAddr)>,
    /// `.got` 所在的输出节（在它开头）与各项的槽号
    got: Option<(usize, HashMap<Slot, usize>)>,
    /// `.got.plt` 所在的输出节（在它开头）
    got_plt: Option<usize>,
    /// 程序头（含 `PT_GNU_STACK`），按输出次序
    segments: Vec<Seg>,
    headers: u64,
    /// 脚本里的数据项（`LONG` 等）：（输出节, 偏移, 字节）
    fills: Vec<(usize, u64, Vec<u8>)>,
    /// 合并过条目的节（不在 `place` 里）：（文件, 节）→（输出节, 各条目的（节内起点, 输出节内偏移, 长度））
    merged: Merged,
}

/// 合并过条目的节，见 [`Image`]
type Merged = HashMap<(usize, usize), (usize, Vec<(u64, u64, u64)>)>;

impl Image {
    /// `PT_TLS`：线程局部的输出节从第一个的起点到最后一个的末尾（同 lld 的 `setPhdrs`），对齐取最大的；没有为 `None`
    fn tls(&self) -> Option<TlsBlock> {
        let mut tls: Vec<&OutSec> = self.outs.iter().filter(|s| s.flags & SHF_ALLOC != 0 && s.flags & SHF_TLS != 0).collect();
        tls.sort_by_key(|s| s.addr);
        let (first, last) = (tls.first()?, tls.last()?);
        Some(TlsBlock { addr: first.addr, memsz: last.addr + last.size - first.addr, align: tls.iter().map(|s| s.align).max().unwrap_or(1) })
    }

    /// `_GLOBAL_OFFSET_TABLE_` 的值：`.got.plt` 或 `.got` 的起点（都在各自输出节的开头）；都没有为 `None`
    fn got_sym(&self) -> Option<u64> {
        self.got_plt.or(self.got.as_ref().map(|g| g.0)).map(|o| self.outs[o].addr)
    }

    /// 第 `fi` 个文件第 `si` 节里偏移 `off` 处在映像里的位置：（输出节, 输出节内偏移）；节没放进来为 `None`
    fn at(&self, fi: usize, si: usize, off: u64) -> Option<(usize, u64)> {
        if let Some((o, ps)) = self.merged.get(&(fi, si)) {
            let i = ps.partition_point(|p| p.0 <= off).checked_sub(1)?;
            return Some((*o, ps[i].1 + off - ps[i].0));
        }
        let &(o, at) = self.place.get(&(fi, si))?;
        Some((o, at + off))
    }
}

/// 摆放输入节时的状态：已放的可合并条目（（输出节, 字节）→ 输出节内偏移）、各合并过的节、要改写的字节（FDE 里指向 CIE
/// 的偏移：（输出节, 偏移, 字节），同脚本的数据项一起写）
#[derive(Default)]
struct Placer {
    seen: HashMap<(usize, Vec<u8>), u64>,
    merged: Merged,
    patches: Vec<(usize, u64, Vec<u8>)>,
}

/// `.eh_frame` 里的一条记录：（节内起点, 长度（含长度字段）, FDE 指向的 CIE 的节内起点；CIE 为 `None`）
type EhRecord = (u64, u64, Option<u64>);

/// `.eh_frame` 节切成记录，另返回零长度的结尾记录的节内起点；有 64 位长度或越界为 `None`
fn eh_records(bytes: &[u8]) -> Option<(Vec<EhRecord>, Vec<u64>)> {
    let word = |at: usize| -> Option<u32> { Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?)) };
    let mut out = Vec::new();
    let mut ends = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        let len = word(at)? as usize;
        if len == 0xffff_ffff {
            return None;
        }
        if len == 0 {
            ends.push(at as u64);
            at += 4;
            continue;
        }
        let id = word(at + 4)? as usize;
        if at + 4 + len > bytes.len() {
            return None;
        }
        let cie = if id == 0 { None } else { Some((at + 4).checked_sub(id)? as u64) };
        out.push((at as u64, (len + 4) as u64, cie));
        at += 4 + len;
    }
    Some((out, ends))
}

/// 一个程序头
#[derive(Debug, Clone, Copy)]
struct Seg {
    /// `p_type`
    kind: u32,
    off: u64,
    addr: u64,
    /// 装载地址 `p_paddr`
    paddr: u64,
    filesz: u64,
    memsz: u64,
    /// `PF_R` 4 / `PF_W` 2 / `PF_X` 1
    flags: u32,
    align: u64,
}

const PT_LOAD: u32 = 1;
const PT_NOTE: u32 = 4;
const PT_PHDR: u32 = 6;
const PT_GNU_STACK: u32 = 0x6474_E551;
const PT_GNU_RELRO: u32 = 0x6474_E552;

impl Seg {
    /// `PT_LOAD`：装载地址与地址相同
    fn load(off: u64, addr: u64, filesz: u64, memsz: u64, flags: u32, page: u64) -> Self {
        Self { kind: PT_LOAD, off, addr, paddr: addr, filesz, memsz, flags, align: page }
    }

    /// `PT_GNU_STACK`：栈不可执行
    fn stack() -> Self {
        Self { kind: PT_GNU_STACK, off: 0, addr: 0, paddr: 0, filesz: 0, memsz: 0, flags: 6, align: 0 }
    }
}

/// 链接器补的符号的取值依据
struct Bounds {
    base: u64,
    /// 文件头的地址（`__global_pointer$` 没有 `.sdata` 时由它算，同 lld）
    ehdr: u64,
    text_end: u64,
    data_end: u64,
    end: u64,
}

impl<'l, A: LinkArch> Session<'l, A> {
    fn add(&mut self, f: &'l ElfFile) -> Result<(), TargetError> {
        let fi = self.files.len();
        self.files.push(f);
        // 同签名的 COMDAT 节组只留第一个
        for (sig, members) in f.groups() {
            if !self.comdats.insert(sig.clone()) {
                self.discarded.extend(members.iter().map(|&m| (fi, m)));
            }
        }
        // `.note.gnu.property` 同 lld 不照搬（lld 在所有输入都带同一特性时另合成一个，这里不合成）
        self.discarded.extend(f.sections().iter().enumerate().filter(|(_, s)| s.name == ".note.gnu.property").map(|(si, _)| (fi, si)));
        // 同 lld 的 initializeSymbols：先登记全部名字（符号表次序），再处理定义，最后处理引用（引用才会载入静态库成员，
        // 所以本文件的定义总在它引出的成员之前生效）
        let ids: Vec<u32> = f.symbols().iter().map(|s| if s.bind == STB_LOCAL || s.name.is_empty() { NO_ID } else { self.intern(&s.name) }).collect();
        for (si, (s, &id)) in f.symbols().iter().zip(&ids).enumerate() {
            if id == NO_ID || !s.defined() {
                continue;
            }
            let g = &mut self.syms[id as usize];
            // 定义在丢弃的节里（重复的 COMDAT）：lld 当它是定义（不引出成员），留着的那组的定义已在前面
            if self.discarded.contains(&(fi, s.shndx as usize)) {
                g.refer.get_or_insert((false, fi));
                continue;
            }
            if s.shndx == SHN_COMMON {
                match g.def {
                    Some(Def::Sym { .. }) => {}
                    Some(Def::Common { size, align }) => g.def = Some(Def::Common { size: size.max(s.size), align: align.max(s.value) }),
                    None => g.def = Some(Def::Common { size: s.size, align: s.value.max(1) }),
                }
                continue;
            }
            let weak = s.bind == STB_WEAK;
            match g.def {
                Some(Def::Sym { file, weak: false, .. }) if !weak => {
                    return Err(TargetError::new(format!("符号 `{}` 重复定义：{} 与 {}", s.name, self.files[file].name(), f.name())));
                }
                Some(Def::Sym { weak: old, .. }) if weak || !old => {}
                _ => g.def = Some(Def::Sym { file: fi, sym: si, weak }),
            }
        }
        self.file_ids.push(ids);
        for (si, s) in f.symbols().iter().enumerate() {
            let id = self.file_ids[fi][si];
            if id == NO_ID || s.defined() {
                continue;
            }
            let g = &mut self.syms[id as usize];
            g.refer.get_or_insert((false, fi)).0 |= s.bind == STB_GLOBAL;
            // 强引用碰到懒符号：立刻载入那个成员
            if s.bind == STB_GLOBAL
                && g.def.is_none()
                && let Some((ai, mi)) = g.lazy
            {
                self.extract(ai, mi)?;
            }
        }
        Ok(())
    }

    /// 全局名字 `name` 的编号，没有就登记
    fn intern(&mut self, name: &'l str) -> u32 {
        *self.ids.entry(name).or_insert_with(|| {
            self.syms.push(GlobalSym { name, def: None, refer: None, lazy: None });
            self.syms.len() as u32 - 1
        })
    }

    /// 输入里出现过的全局名字
    fn global(&self, name: &str) -> Option<&GlobalSym<'l>> {
        self.ids.get(name).map(|&id| &self.syms[id as usize])
    }

    /// 第 `fi` 个文件的第 `idx` 个符号的全局定义
    fn def_of(&self, fi: usize, idx: u32) -> Option<Def> {
        self.syms.get(self.file_ids[fi][idx as usize] as usize)?.def
    }

    /// COMMON 符号的编号，按名字排
    fn commons(&self) -> Vec<u32> {
        let mut v: Vec<u32> = (0..).zip(&self.syms).filter(|(_, g)| matches!(g.def, Some(Def::Common { .. }))).map(|(id, _)| id).collect();
        v.sort_unstable_by_key(|&id| self.syms[id as usize].name);
        v
    }

    /// 定好地址以后名字 `name` 的地址
    fn address_of(&self, img: &Image, name: &str) -> Option<u64> {
        let s = match self.ids.get(name) {
            Some(&id) => img.globals[id as usize],
            None => img.extra.iter().find(|(n, _)| n == name).map(|(_, s)| *s),
        };
        s.map(|s| s.addr)
    }

    /// 按输入的次序解析符号（同 lld）：目标文件直接载入；静态库的成员按次序登记懒符号，登记时已有强引用而未定义就载入
    fn resolve(&mut self, inputs: &'l [Input]) -> Result<(), TargetError> {
        for input in inputs {
            match input {
                Input::Object(f) => self.add(f)?,
                Input::Archive(members) => {
                    let ai = self.archives.len();
                    self.archives.push(members);
                    for (mi, m) in members.iter().enumerate() {
                        for s in m.symbols() {
                            if self.extracted.contains(&(ai, mi)) {
                                break;
                            }
                            if s.bind == STB_LOCAL || s.name.is_empty() || !s.defined() {
                                continue;
                            }
                            let id = self.intern(&s.name);
                            let g = &mut self.syms[id as usize];
                            if g.def.is_some() {
                                continue;
                            }
                            if g.refer.is_some_and(|r| r.0) {
                                self.extract(ai, mi)?;
                            } else {
                                g.lazy.get_or_insert((ai, mi));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// 载入第 `ai` 个静态库的第 `mi` 个成员（载入过的不再载入）
    fn extract(&mut self, ai: usize, mi: usize) -> Result<(), TargetError> {
        if !self.extracted.insert((ai, mi)) {
            return Ok(());
        }
        let m = &self.archives[ai][mi];
        self.add(m)
    }

    fn layout(&self, base: u64) -> Result<Image, TargetError> {
        let a = self.arch;
        let word = if a.class64() { 8 } else { 4 };
        let mut outs: Vec<OutSec> = Vec::new();
        let mut by_name: HashMap<String, usize> = HashMap::new();
        let mut place = HashMap::new();
        let mut get_out = |outs: &mut Vec<OutSec>, name: &str, kind: u32, flags: u64| -> usize {
            *by_name.entry(name.into()).or_insert_with(|| {
                outs.push(OutSec::new(name, kind, flags));
                outs.len() - 1
            })
        };
        let mut placer = Placer::default();
        // 合并节；`.eh_frame` 同 lld 的合成节排在别的输入节之后
        let inputs = self.files.iter().enumerate().flat_map(|(fi, f)| f.sections().iter().enumerate().map(move |(si, s)| (fi, si, s)));
        let (eh, rest): (Vec<_>, Vec<_>) = inputs.partition(|(_, _, s)| s.name == ".eh_frame");
        for (fi, si, s) in rest.into_iter().chain(eh) {
            if s.flags & SHF_ALLOC == 0 || self.discarded.contains(&(fi, si)) {
                continue;
            }
            let o = get_out(&mut outs, out_name(&s.name), input_kind(s), s.flags);
            let out = &mut outs[o];
            if s.kind != SHT_NOBITS {
                out.nobits = false;
                out.kind = if out.kind == SHT_NOBITS { SHT_PROGBITS } else { out.kind };
            }
            out.align = out.align.max(s.align.max(1));
            out.flags |= s.flags & OUT_FLAGS;
            out.entsize = Some(if out.entsize.is_none_or(|e| e == s.entsize) { s.entsize } else { 0 });
            let mut here = out.size;
            self.put(o, fi, si, &mut here, 0, &mut placer, &mut place);
            out.size = here;
        }
        // COMMON 进 .bss
        let mut commons = HashMap::new();
        for id in self.commons() {
            if let Some(Def::Common { size, align }) = self.syms[id as usize].def {
                let o = get_out(&mut outs, ".bss", SHT_NOBITS, SHF_ALLOC | SHF_WRITE);
                let out = &mut outs[o];
                let at = out.size.next_multiple_of(align);
                out.size = at + size;
                out.align = out.align.max(align);
                commons.insert(id, (o, at));
            }
        }
        let plan = self.got_plan(&place)?;
        let got = plan.got.map(|size| {
            let o = get_out(&mut outs, ".got", SHT_PROGBITS, SHF_ALLOC | SHF_WRITE);
            outs[o].size = size;
            outs[o].align = word;
            (o, plan.slots)
        });
        let got_plt = plan.got_plt.map(|size| {
            let o = get_out(&mut outs, ".got.plt", SHT_PROGBITS, SHF_ALLOC | SHF_WRITE);
            outs[o].size = size;
            outs[o].align = word;
            o
        });
        // 定地址
        let mut order: Vec<usize> = (0..outs.len()).collect();
        order.sort_by_key(|&i| (outs[i].seg, outs[i].rank(), i));
        let present: [bool; 3] = core::array::from_fn(|seg| order.iter().any(|&i| outs[i].seg == seg));
        let attrs = self.riscv_attributes()?;
        let tls_align = outs.iter().filter(|s| s.flags & SHF_TLS != 0).map(|s| s.align).max();
        let phnum = 1 + (0..3).filter(|&g| g == 0 || present[g]).count() as u64 + u64::from(attrs.is_some()) + u64::from(tls_align.is_some());
        let headers = if a.class64() { 64 + phnum * 56 } else { 52 + phnum * 32 };
        let page = a.page_size();
        let (mut off, mut addr) = (headers, base + headers);
        let mut segments = [None; 3];
        for (seg, slot) in segments.iter_mut().enumerate() {
            if seg != 0 && !present[seg] {
                continue;
            }
            if seg != 0 {
                addr = addr.next_multiple_of(page) + off % page;
            }
            let start = if seg == 0 { (0, base) } else { (off, addr) };
            let in_seg: Vec<usize> = order.iter().copied().filter(|&i| outs[i].seg == seg).collect();
            let mut first_tls = true;
            for i in in_seg {
                let s = &mut outs[i];
                if s.align > page {
                    return Err(TargetError::new(format!("节 {} 要求按 {} 对齐，超过页大小", s.name, s.align)));
                }
                let tls = s.flags & SHF_TLS != 0;
                // 第一个线程局部的节按 `PT_TLS` 的对齐放（同 lld 的 fixSectionAlignments），`.tbss` 不占后面节的地址
                let align = if tls && std::mem::take(&mut first_tls) { tls_align.unwrap_or(1) } else { s.align };
                let saved = addr;
                let pad = addr.next_multiple_of(align) - addr;
                addr += pad;
                if !s.nobits {
                    off += pad;
                }
                s.addr = addr;
                s.offset = off;
                addr += s.size;
                if !s.nobits {
                    off += s.size;
                }
                if tls && s.nobits {
                    addr = saved;
                }
            }
            *slot = Some((start.0, start.1, off, addr));
        }
        let rw_start = segments[2].map_or(base + headers, |s| s.1);
        let text_end = segments[1].map_or(base + headers, |s| s.3);
        let (data_end, end) = segments[2].map_or((rw_start, rw_start), |s| (s.1 + (s.2 - s.0), s.3));
        let bounds = Bounds { base, ehdr: base, text_end, data_end, end };
        let mut segments: Vec<Seg> = segments
            .iter()
            .enumerate()
            .filter_map(|(seg, s)| s.map(|(off, addr, end_off, end_addr)| Seg::load(off, addr, end_off - off, end_addr - addr, [4, 5, 6][seg], page)))
            .collect();
        segments.extend(tls_segment(&outs));
        segments.push(Seg::stack());
        let mut fills = placer.patches;
        if let Some(bytes) = attrs {
            segments.push(attributes_out(&mut outs, &mut fills, off, bytes));
        }
        order.extend(order.len()..outs.len());
        self.finish(Image { outs, order, place, globals: Vec::new(), extra: Vec::new(), got, got_plt, segments, headers, fills, merged: placer.merged }, &commons, &bounds, HashMap::new())
    }

    /// 可合并（`SHF_MERGE`、没有重定位、不是 `SHT_NOBITS`）的节切成的条目：（节内起点, 长度）；不可合并为 `None`
    fn merge_pieces(&self, fi: usize, si: usize) -> Option<Vec<(u64, u64)>> {
        let f = self.files[fi];
        let s = &f.sections()[si];
        if s.flags & SHF_MERGE == 0 || s.kind == SHT_NOBITS || s.entsize == 0 || !f.relocs(si).is_ok_and(|r| r.is_empty()) {
            return None;
        }
        let bytes = f.bytes(si);
        if s.flags & SHF_STRINGS != 0 {
            // 字符串（只做一字节宽的）：到 NUL（含）为止
            if s.entsize != 1 || bytes.last() != Some(&0) {
                return None;
            }
            let mut out = Vec::new();
            let mut start = 0;
            for (i, &b) in bytes.iter().enumerate() {
                if b == 0 {
                    out.push((start as u64, (i + 1 - start) as u64));
                    start = i + 1;
                }
            }
            return Some(out);
        }
        if s.size % s.entsize != 0 {
            return None;
        }
        Some((0..s.size / s.entsize).map(|k| (k * s.entsize, s.entsize)).collect())
    }

    /// 全部 `.eh_frame` 输入节按记录合并后放进输出节 `o`（见模块文档），第一次遇到 `.eh_frame` 时一次放完；之后的已放过。
    /// 有切不开的输入节时都不合并，返回 `false`
    fn put_eh_frames(&self, o: usize, here: &mut u64, start: u64, placer: &mut Placer) -> bool {
        let inputs: Vec<(usize, usize)> = self
            .files
            .iter()
            .enumerate()
            .flat_map(|(fi, f)| f.sections().iter().enumerate().map(move |(si, s)| (fi, si, s)))
            .filter(|(fi, si, s)| s.name == ".eh_frame" && s.kind != SHT_NOBITS && s.flags & SHF_ALLOC != 0 && !self.discarded.contains(&(*fi, *si)))
            .map(|(fi, si, _)| (fi, si))
            .collect();
        if inputs.iter().any(|k| placer.merged.contains_key(k)) {
            return true;
        }
        let mut parsed = Vec::with_capacity(inputs.len());
        for &(fi, si) in &inputs {
            let (Some((recs, ends)), Ok(rels)) = (eh_records(self.files[fi].bytes(si)), self.files[fi].relocs(si)) else { return false };
            parsed.push((fi, si, recs, ends, rels));
        }
        // CIE 分组：（代表的（文件, 节, 记录）, 各 FDE（文件, 节, 记录））；没有重定位的按内容去重
        let mut groups: Vec<((usize, usize, EhRecord), Vec<(usize, usize, EhRecord)>)> = Vec::new();
        let mut by_key: HashMap<(Vec<u8>, Option<(usize, usize, u64)>), usize> = HashMap::new();
        let mut cie_group: HashMap<(usize, usize, u64), usize> = HashMap::new();
        for (fi, si, recs, _, rels) in &parsed {
            let (fi, si) = (*fi, *si);
            let f = self.files[fi];
            let bytes = f.bytes(si);
            let has_rel = |from: u64, len: u64| rels.iter().any(|r| (from..from + len).contains(&r.offset));
            // 每个 FDE 都要找 pc_begin 处的重定位与它的 CIE：先按偏移建表（同名取第一个，与 find 一致），免得每个都扫全节（M29）
            let mut rel_at: HashMap<u64, usize> = HashMap::with_capacity(rels.len());
            for (k, r) in rels.iter().enumerate() {
                rel_at.entry(r.offset).or_insert(k);
            }
            let mut cie_rec: HashMap<u64, usize> = HashMap::new();
            for (k, r) in recs.iter().enumerate() {
                if r.2.is_none() {
                    cie_rec.entry(r.0).or_insert(k);
                }
            }
            for &fde in recs {
                let (from, len, Some(cie_at)) = fde else { continue };
                // 函数所在的节被丢弃：pc_begin（记录里第 8 字节起）的重定位指向的节不在了
                let dead = rel_at.get(&(from + 8)).map(|&k| &rels[k]).and_then(|r| f.symbols().get(r.sym as usize)).is_some_and(|s| {
                    let sec = s.shndx as usize;
                    s.defined() && s.shndx != SHN_ABS && (self.discarded.contains(&(fi, sec)) || f.sections().get(sec).is_none_or(|x| x.flags & SHF_ALLOC == 0))
                });
                if dead {
                    continue;
                }
                let Some(&cie) = cie_rec.get(&cie_at).map(|&k| &recs[k]) else { return false };
                let g = *cie_group.entry((fi, si, cie_at)).or_insert_with(|| {
                    let body = bytes[cie.0 as usize..(cie.0 + cie.1) as usize].to_vec();
                    let key = (body, has_rel(cie.0, cie.1).then_some((fi, si, cie.0)));
                    *by_key.entry(key).or_insert_with(|| {
                        groups.push(((fi, si, cie), Vec::new()));
                        groups.len() - 1
                    })
                });
                groups[g].1.push((fi, si, (from, len, Some(cie_at))));
            }
        }
        let mut maps: HashMap<(usize, usize), Vec<(u64, u64, u64)>> = inputs.iter().map(|&k| (k, Vec::new())).collect();
        let align = inputs.iter().map(|&(fi, si)| self.files[fi].sections()[si].align.max(1)).max().unwrap_or(1);
        *here = here.next_multiple_of(align);
        let mut cie_out: HashMap<usize, u64> = HashMap::new();
        for (g, ((cfi, csi, cie), fdes)) in groups.iter().enumerate() {
            let at = *here - start;
            cie_out.insert(g, at);
            maps.get_mut(&(*cfi, *csi)).expect("输入节").push((cie.0, at, cie.1));
            *here += cie.1;
            for &(fi, si, (from, len, _)) in fdes {
                let at = *here - start;
                maps.get_mut(&(fi, si)).expect("输入节").push((from, at, len));
                // CIE 指针：本字段的位置减 CIE 的起点
                placer.patches.push((o, at + 4, ((at + 4 - cie_out[&g]) as u32).to_le_bytes().to_vec()));
                *here += len;
            }
        }
        // 末尾一个零长度记录作结束标记（同 lld：glibc 的展开器靠它找到结尾）；输入里的零长度记录（其上的符号，如
        // `__EH_FRAME_LIST_END__`）都指到它
        let end = *here - start;
        *here += 4;
        for (fi, si, _, ends, _) in &parsed {
            maps.get_mut(&(*fi, *si)).expect("输入节").extend(ends.iter().map(|&e| (e, end, 4)));
        }
        // 同内容的别的 CIE 指到代表那里（其中的符号按代表的位置算）
        for (&(fi, si, cie_at), &g) in &cie_group {
            let (rfi, rsi, rcie) = groups[g].0;
            if (rfi, rsi, rcie.0) != (fi, si, cie_at) {
                maps.get_mut(&(fi, si)).expect("输入节").push((cie_at, cie_out[&g], rcie.1));
            }
        }
        for (k, mut map) in maps {
            map.sort_unstable();
            placer.merged.insert(k, (o, map));
        }
        true
    }

    /// 第 `fi` 个文件第 `si` 节放进输出节 `o` 的 `*here` 处（`here - start` 为输出节内偏移），`*here` 移到放完的末尾：可合并的
    /// 逐条目放，输出节里已有同样字节的条目就共用；否则整节放，记进 `place`
    fn put(&self, o: usize, fi: usize, si: usize, here: &mut u64, start: u64, placer: &mut Placer, place: &mut HashMap<(usize, usize), (usize, u64)>) {
        let s = &self.files[fi].sections()[si];
        let align = s.align.max(1);
        if s.name == ".eh_frame" && s.kind != SHT_NOBITS && self.put_eh_frames(o, here, start, placer) {
            return;
        }
        let Some(pieces) = self.merge_pieces(fi, si) else {
            *here = here.next_multiple_of(align);
            place.insert((fi, si), (o, *here - start));
            *here += self.input_size(fi, si);
            return;
        };
        let bytes = self.files[fi].bytes(si);
        let mut map = Vec::with_capacity(pieces.len());
        for (from, len) in pieces {
            let key = (o, bytes[from as usize..(from + len) as usize].to_vec());
            let at = *placer.seen.entry(key).or_insert_with(|| {
                *here = here.next_multiple_of(align);
                let at = *here - start;
                *here += len;
                at
            });
            map.push((from, at, len));
        }
        placer.merged.insert((fi, si), (o, map));
    }

    /// 定好地址后：全局符号的地址（含 COMMON `commons`：编号 →（输出节, 偏移）、脚本赋值 `script_syms`）、只在被引用而又没
    /// 定义时补的链接器符号（取值依据 `b`）；还有强引用没定义就报错
    fn finish(&self, mut img: Image, commons: &HashMap<u32, (usize, u64)>, b: &Bounds, script_syms: HashMap<String, u64>) -> Result<Image, TargetError> {
        let outs = &img.outs;
        let got_sym = img.got_sym();
        let tls = img.tls();
        let base = b.base;
        // 全局符号的地址
        let mut globals = vec![None; self.syms.len()];
        for ((id, g), slot) in (0..).zip(&self.syms).zip(&mut globals) {
            let name = g.name;
            let Some(def) = g.def else { continue };
            *slot = Some(match def {
                Def::Sym { file, sym, .. } => {
                    let s = &self.files[file].symbols()[sym];
                    if s.shndx == SHN_ABS {
                        SymAddr { addr: s.value, out: None, kind: s.kind, size: s.size }
                    } else {
                        let sec = s.shndx as usize;
                        let value = self.relaxed_offset(file, sec, s.value);
                        let size = self.relaxed_offset(file, sec, s.value + s.size) - value;
                        let (o, at) = img.at(file, sec, value).ok_or_else(|| TargetError::new(format!("符号 `{name}` 所在的节被丢弃")))?;
                        // 线程局部符号取它在 `PT_TLS` 里的偏移（同 lld 的 `getVA`）
                        let base = if s.kind == STT_TLS { tls.ok_or_else(|| TargetError::new(format!("线程局部符号 `{name}` 不在线程局部的节里")))?.addr } else { 0 };
                        SymAddr { addr: outs[o].addr + at - base, out: Some(o), kind: s.kind, size }
                    }
                }
                Def::Common { size, .. } => {
                    let (o, at) = commons[&id];
                    SymAddr { addr: outs[o].addr + at, out: Some(o), kind: 1, size }
                }
            });
        }
        // 链接器提供的符号
        let find = |n: &str| outs.iter().position(|s| s.name == n);
        let bounds = |n: &str| find(n).map(|o| (outs[o].addr, outs[o].addr + outs[o].size));
        for (n, v) in script_syms {
            let v = SymAddr::absolute(v);
            match self.ids.get(n.as_str()) {
                Some(&id) => globals[id as usize] = Some(v),
                None => img.extra.push((n, v)),
            }
        }
        // 被引用而又没有定义的名字的编号
        let unresolved = |globals: &[Option<SymAddr>], n: &str| {
            let id = *self.ids.get(n)? as usize;
            (self.syms[id].refer.is_some() && globals[id].is_none()).then_some(id)
        };
        let mut provide: Vec<(&str, u64)> = Vec::new();
        for p in ["preinit_array", "init_array", "fini_array"] {
            // 没有这个节：同 lld 定在文件头处
            let (s, e) = bounds(&format!(".{p}")).unwrap_or((b.ehdr, b.ehdr));
            provide.push((if p == "preinit_array" { "__preinit_array_start" } else if p == "init_array" { "__init_array_start" } else { "__fini_array_start" }, s));
            provide.push((if p == "preinit_array" { "__preinit_array_end" } else if p == "init_array" { "__init_array_end" } else { "__fini_array_end" }, e));
        }
        if let Some(v) = got_sym {
            provide.push(("_GLOBAL_OFFSET_TABLE_", v));
        }
        provide.push(("__global_pointer$", bounds(".sdata").map_or(b.ehdr, |b| b.0) + 0x800));
        provide.push(("__ehdr_start", base));
        provide.push(("__executable_start", base));
        let (text_end, data_end, end) = (b.text_end, b.data_end, b.end);
        for (n, v) in [("_etext", text_end), ("etext", text_end), ("_edata", data_end), ("edata", data_end), ("_end", end), ("end", end)] {
            provide.push((n, v));
        }
        provide.push(("__bss_start", bounds(".bss").map_or(data_end, |b| b.0)));
        for (n, v) in provide {
            if let Some(id) = unresolved(&globals, n) {
                globals[id] = Some(SymAddr::absolute(v));
            }
        }
        // `_TLS_MODULE_BASE_`：`PT_TLS` 的起点（偏移 0），线程局部
        if let Some(id) = unresolved(&globals, TLS_MODULE_BASE)
            && let Some(o) = tls.and_then(|t| outs.iter().position(|s| s.flags & SHF_TLS != 0 && s.addr == t.addr))
        {
            globals[id] = Some(SymAddr { addr: 0, out: Some(o), kind: STT_TLS, size: 0 });
        }
        // 仍未定义的强引用
        let mut missing: Vec<(&str, usize)> = self.syms.iter().zip(&globals).filter(|(_, a)| a.is_none()).filter_map(|(g, _)| g.refer.filter(|r| r.0).map(|r| (g.name, r.1))).collect();
        if !missing.is_empty() {
            missing.sort();
            let list: Vec<String> = missing.iter().take(10).map(|(n, f)| format!("`{n}`（{}）", self.files[*f].name())).collect();
            return Err(TargetError::new(format!("未定义的符号：{}", list.join("、"))));
        }
        img.globals = globals;
        Ok(img)
    }

    /// GOT（同 lld 的 `GotSection` / `GotPltSection`）：开头留 [`LinkArch::got_header`] 个槽，之后每个用到 GOT 的符号（放进来的节
    /// `place` 里的重定位，松弛掉的不算）一槽；`.got` 在有槽、有松弛成相对 PC 的 GOT 重定位、或 `_GLOBAL_OFFSET_TABLE_` 被引用而
    /// 定在 `.got` 时要；`.got.plt`（只有头）在有相对 GOT 起点的重定位、或 `_GLOBAL_OFFSET_TABLE_` 被引用而定在 `.got.plt` 时要
    fn got_plan(&self, place: &HashMap<(usize, usize), (usize, u64)>) -> Result<GotPlan, TargetError> {
        let a = self.arch;
        let mut keys: Vec<Slot> = Vec::new();
        let gsym = self.global("_GLOBAL_OFFSET_TABLE_").is_some_and(|g| g.refer.is_some());
        let (mut got, mut got_plt) = (gsym && !a.got_base_in_got_plt(), gsym && a.got_base_in_got_plt());
        for &(fi, si) in place.keys() {
            let relocs = self.files[fi].relocs(si)?;
            let mut skip = false;
            for r in relocs {
                // TLS 松弛一起改写掉的下一条（对 `__tls_get_addr` 的调用）不算
                if std::mem::take(&mut skip) {
                    continue;
                }
                skip = a.skips_next(r.r_type);
                if let Some(k) = a.tls_got(r.r_type) {
                    keys.push((self.got_key(fi, &r), Some(k)));
                }
                if a.uses_got_base(r.r_type) {
                    if a.got_base_in_got_plt() {
                        got_plt = true;
                    } else {
                        got = true;
                    }
                }
                if a.uses_got(r.r_type) {
                    match self.got_relax(fi, si, &r) {
                        None => keys.push((self.got_key(fi, &r), None)),
                        Some(k) => got |= k == got_relax::GotRelax::Pc,
                    }
                }
            }
        }
        // 同一符号先地址、再 GD（两槽）、再 IE
        keys.sort_unstable();
        keys.dedup();
        let mut n = a.got_header() as usize;
        let mut slots: HashMap<Slot, usize> = HashMap::new();
        for k in keys {
            let size = if k.1 == Some(TlsGot::Gd) { 2 } else { 1 };
            slots.insert(k, n);
            n += size;
        }
        let word = if a.class64() { 8 } else { 4 };
        let got = (got || !slots.is_empty()).then(|| n as u64 * word);
        Ok(GotPlan { slots, got, got_plt: got_plt.then_some(GOT_PLT_HEADER * word) })
    }

    /// 重定位的符号是线程局部的：返回它的名字（全局的看解析到的定义；`_TLS_MODULE_BASE_` 也算）
    fn tls_symbol(&self, img: &Image, fi: usize, idx: u32) -> Option<&str> {
        let s = self.files[fi].symbols().get(idx as usize)?;
        let tls = if s.bind == STB_LOCAL || s.kind == STT_TLS { s.kind == STT_TLS } else { self.global_addr(img, fi, idx).is_some_and(|a| a.kind == STT_TLS) };
        tls.then_some(s.name.as_str())
    }

    fn got_key(&self, fi: usize, r: &Rel) -> GotKey {
        let s = &self.files[fi].symbols()[r.sym as usize];
        if s.bind == STB_LOCAL { GotKey::Local(fi, r.sym) } else { GotKey::Global(self.file_ids[fi][r.sym as usize]) }
    }

    /// 第 `fi` 个文件的第 `idx` 个符号（全局的）定在哪；没有定义为 `None`
    fn global_addr(&self, img: &Image, fi: usize, idx: u32) -> Option<SymAddr> {
        *img.globals.get(self.file_ids[fi][idx as usize] as usize)?
    }

    /// 符号的地址，以及它是不是未定义的弱符号
    fn symbol_value(&self, img: &Image, fi: usize, idx: u32) -> Result<(u64, bool), TargetError> {
        let f = self.files[fi];
        let s = f.symbols().get(idx as usize).ok_or_else(|| TargetError::new(format!("{}：重定位的符号下标越界", f.name())))?;
        if s.bind == STB_LOCAL {
            if !s.defined() {
                return Ok((0, false));
            }
            if s.shndx == SHN_ABS {
                return Ok((s.value, false));
            }
            let (o, at) = img.at(fi, s.shndx as usize, self.relaxed_offset(fi, s.shndx as usize, s.value)).ok_or_else(|| {
                let what = if s.kind == STT_SECTION { f.sections().get(s.shndx as usize).map_or("?", |x| x.name.as_str()) } else { s.name.as_str() };
                TargetError::new(format!("{}：重定位引用了被丢弃的节里的 `{what}`", f.name()))
            })?;
            // 线程局部符号取它在 `PT_TLS` 里的偏移
            let base = if s.kind == STT_TLS { img.tls().map_or(0, |t| t.addr) } else { 0 };
            return Ok((img.outs[o].addr + at - base, false));
        }
        match self.global_addr(img, fi, idx) {
            Some(v) => Ok((v.addr, false)),
            None if s.bind == STB_WEAK || !s.defined() => Ok((0, true)),
            None => Err(TargetError::new(format!("未定义的符号 `{}`", s.name))),
        }
    }

    /// 文件里从开头到最后一个节末尾的内容，重定位已套用；文件头留空。占一整块的输入节各写各的那一段，按 `exec` 并行
    fn contents(&self, img: &Image, exec: &MultiThreadExecutor) -> Result<Vec<u8>, TargetError> {
        let a = self.arch;
        let outs = &img.outs;
        let end = outs.iter().filter(|s| !s.nobits).map(|s| s.offset + s.size).fold(img.headers, u64::max);
        let mut file = vec![0u8; end as usize];
        let addrs = Addrs {
            img,
            got: img.got.as_ref().map_or(0, |(o, _)| outs[*o].addr),
            got_sym: img.got_sym().unwrap_or(0),
            tls: img.tls().unwrap_or_default(),
            word: if a.class64() { 8 } else { 4 },
        };
        // 整块放的输入节：（文件里的起点, 长度, 文件, 节, 输出节, 输出节内偏移）
        let mut parts = Vec::with_capacity(img.place.len());
        for (&(fi, si), &(o, at)) in &img.place {
            if !outs[o].nobits {
                parts.push((outs[o].offset + at, self.input_size(fi, si), fi, si, o, at));
            } else if !self.section_data(fi, si)?.1.is_empty() {
                let f = self.files[fi];
                return Err(TargetError::new(format!("{}：重定位作用在不占文件字节的节 {} 上", f.name(), f.sections()[si].name)));
            }
        }
        parts.sort_unstable();
        // 可执行节里没有输入节的地方填陷阱指令
        if a.trap_fill() != 0 {
            let mut next: Vec<u64> = outs.iter().map(|s| s.offset).collect();
            let traps = |s: &OutSec| s.flags & SHF_EXECINSTR != 0 && !s.nobits;
            for &(from, len, _, _, o, _) in &parts {
                if traps(&outs[o]) && from >= next[o] {
                    file[next[o] as usize..from as usize].fill(a.trap_fill());
                    next[o] = from + len;
                }
            }
            for (s, from) in outs.iter().zip(next).filter(|(s, _)| traps(s)) {
                file[from as usize..(s.offset + s.size) as usize].fill(a.trap_fill());
            }
        }
        // 切成互不重叠的段，凑成每份差不多大的几份
        let share = (end / (exec.threads() as u64 * 4)).max(MIN_SHARE);
        let mut shares = vec![Vec::new()];
        let (mut rest, mut pos, mut full) = (file.as_mut_slice(), 0, share);
        for (from, len, fi, si, o, at) in parts {
            let gap = from.checked_sub(pos).ok_or_else(|| TargetError::new(format!("{}：节 {} 与别的节重叠", self.files[fi].name(), self.files[fi].sections()[si].name)))?;
            let (mine, tail) = std::mem::take(&mut rest)[gap as usize..].split_at_mut(len as usize);
            (rest, pos) = (tail, from + len);
            if from >= full {
                shares.push(Vec::new());
                full = from + share;
            }
            shares.last_mut().expect("至少一份").push((fi, si, outs[o].addr + at, mine));
        }
        let mut errors: Vec<Option<TargetError>> = shares.iter().map(|_| None).collect();
        let addrs = &addrs;
        exec.scope(|s| {
            for (share, error) in shares.into_iter().zip(&mut errors) {
                let run = move || {
                    *error = share.into_iter().try_for_each(|(fi, si, addr, data)| self.fill_section(addrs, (fi, si), addr, data)).err();
                };
                s.execute(run, None);
            }
        });
        if let Some(e) = errors.into_iter().flatten().next() {
            return Err(e);
        }
        // 合并过的节逐条目写：几个输入节可以共用一个条目
        let mut put = |o: usize, at: u64, bytes: &[u8]| {
            let at = (outs[o].offset + at) as usize;
            file[at..at + bytes.len()].copy_from_slice(bytes);
        };
        for (&(fi, si), (o, pieces)) in &img.merged {
            let bytes = self.files[fi].bytes(si);
            for &(from, at, len) in pieces {
                put(*o, at, &bytes[from as usize..(from + len) as usize]);
            }
        }
        for (o, at, bytes) in &img.fills {
            put(*o, *at, bytes);
        }
        // GOT 槽
        if let Some((o, slots)) = &img.got {
            let word = addrs.word;
            for (&(key, kind), &n) in slots {
                let v = match key {
                    GotKey::Global(id) => img.globals.get(id as usize).copied().flatten().map_or(0, |s| s.addr),
                    GotKey::Local(fi, idx) => self.symbol_value(img, fi, idx)?.0,
                };
                // 地址；GD：模块号 1 与 DTPREL；IE：相对线程指针的偏移（静态链接，同 lld 写成常量）
                let vals = match kind {
                    None => vec![v],
                    Some(TlsGot::Gd) => vec![1, v.wrapping_sub(a.dtp_offset())],
                    Some(TlsGot::Ie) => vec![a.tp_offset(v, &addrs.tls) as u64],
                };
                for (k, v) in vals.into_iter().enumerate() {
                    put(*o, ((n + k) * word) as u64, &v.to_le_bytes()[..word]);
                }
            }
        }
        let mut merged: Vec<_> = img.merged.iter().collect();
        merged.sort_unstable_by_key(|(k, _)| **k);
        for (&at, (o, pieces)) in merged {
            let (_, rels) = self.section_data(at.0, at.1)?;
            let s = &outs[*o];
            self.relocate(addrs, at, rels, s.addr, pieces, &mut file[s.offset as usize..(s.offset + s.size) as usize])?;
        }
        Ok(file)
    }

    /// 写一个整块放的输入节：`data` 是它在文件里的那一段，地址为 `addr`
    fn fill_section(&self, addrs: &Addrs<'_>, (fi, si): (usize, usize), addr: u64, data: &mut [u8]) -> Result<(), TargetError> {
        let (bytes, rels) = self.section_data(fi, si)?;
        // 占内存不占文件的输入节（`.bss`）并进了有内容的输出节：全 0
        if self.files[fi].sections()[si].kind == SHT_NOBITS { data.fill(0) } else { data[..bytes.len()].copy_from_slice(&bytes) }
        self.relocate(addrs, (fi, si), rels, addr, &[(0, 0, u64::MAX)], data)
    }

    /// 第 `fi` 个文件第 `si` 节的重定位 `rels` 套用到 `data`（起点的地址为 `addr`）；`pieces` 是节的各段
    /// （节内起点, `data` 内偏移, 长度），落在各段之外（合并时丢掉的条目里）的不套用
    fn relocate(&self, addrs: &Addrs<'_>, (fi, si): (usize, usize), mut rels: Vec<Rel>, addr: u64, pieces: &[(u64, u64, u64)], data: &mut [u8]) -> Result<(), TargetError> {
        let a = self.arch;
        let f = self.files[fi];
        // 重定位所在处在 `data` 里的偏移
        let out_at = |off: u64| -> Option<u64> {
            let p = pieces[pieces.partition_point(|p| p.0 <= off).checked_sub(1)?];
            (off - p.0 < p.2).then_some(p.1 + off - p.0)
        };
        rels.retain(|r| out_at(r.offset).is_some());
        if rels.is_empty() {
            return Ok(());
        }
        let img = addrs.img;
        let mut his: HashMap<u64, i64> = HashMap::new();
        let mut items = Vec::with_capacity(rels.len());
        for r in &rels {
            let (mut symbol, undefined_weak) = self.symbol_value(img, fi, r.sym)?;
            let written = r.addend.unwrap_or_else(|| a.implicit_addend(r.r_type, f.bytes(si), r.offset as usize));
            let mut addend = written;
            // 指向合并过条目的节：节 + 加数按条目换算
            if let Some(s) = f.symbols().get(r.sym as usize)
                && s.kind == STT_SECTION
                && img.merged.contains_key(&(fi, s.shndx as usize))
            {
                let (o, at) = img.at(fi, s.shndx as usize, s.value.wrapping_add_signed(addend)).ok_or_else(|| TargetError::new(format!("{}：重定位指向合并节外", f.name())))?;
                symbol = img.outs[o].addr + at;
                addend = 0;
            }
            let kind = if let Some(k) = a.tls_got(r.r_type) {
                Some(Some(k))
            } else {
                (a.uses_got(r.r_type) && self.got_relax(fi, si, r).is_none()).then_some(None)
            };
            let key = self.got_key(fi, r);
            let got_slot = match kind {
                Some(kind) => {
                    let (_, slots) = img.got.as_ref().expect("有 GOT 重定位就有 .got");
                    addrs.got + (slots[&(key, kind)] * addrs.word) as u64
                }
                None => 0,
            };
            let tp = match self.tls_symbol(img, fi, r.sym) {
                Some(name) if name == TLS_MODULE_BASE => 0,
                Some(_) => a.tp_offset(symbol, &addrs.tls),
                None => 0,
            };
            let at = out_at(r.offset).expect("已滤掉落在丢掉条目里的");
            let v = RelocValue { place: addr + at, symbol, addend, got_slot, got: addrs.got_sym, undefined_weak, hi: 0, tp, relax: self.relax };
            if let Some(h) = a.hi_value(r.r_type, &v) {
                his.insert(v.place, h);
            }
            items.push(Item { r_type: r.r_type, key, relaxable: self.relax && self.relaxable_symbol(fi, r.sym), addend: written, v, at: at as usize });
        }
        for (r, it) in rels.iter().zip(&mut items) {
            if a.is_lo_part(r.r_type) {
                it.v.hi = *his.get(&it.v.symbol).ok_or_else(|| TargetError::new(format!("{}：{} 偏移 {:#x} 的低位重定位找不到配对的高位部分", f.name(), f.sections()[si].name, r.offset)))?;
            }
        }
        let err = |r: &Rel, e: String| {
            let sym = f.symbols().get(r.sym as usize).map_or("", |s| s.name.as_str());
            TargetError::new(format!("{}：{} 偏移 {:#x}（符号 `{sym}`）：{e}", f.name(), f.sections()[si].name, r.offset))
        };
        // AArch64 的 ADRP 松弛（同 lld，在套用时成对改写）
        let adrp = (self.relax && a.adrp_relax()).then(|| AdrpRelax::new(&items, data));
        let mut i = 0;
        while i < rels.len() {
            let (r, it) = (&rels[i], &items[i]);
            if a.skips_next(r.r_type) {
                a.apply(r.r_type, &it.v, data, it.at).map_err(|e| err(r, e))?;
                i += 2;
                continue;
            }
            if let Some(x) = &adrp
                && x.try_pair(a, &items, i, data).map_err(|e| err(r, e))?
            {
                i += 2;
                continue;
            }
            match self.got_relax(fi, si, r) {
                Some(k) => apply_got_relax(k, it.v.sa(), it.v.place, data, it.at),
                None => a.apply(r.r_type, &it.v, data, it.at),
            }
            .map_err(|e| err(r, e))?;
            i += 1;
        }
        Ok(())
    }

    fn write(&self, img: &Image, entry: u64, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError> {
        let a = self.arch;
        let c64 = a.class64();
        let w = if c64 { 8 } else { 4 };
        // 节内容；其后的符号表、节头表另放一块，先后写出
        let mut file = self.contents(img, exec)?;
        let start = file.len();
        let mut tail = Vec::new();
        let pad = |tail: &mut Vec<u8>| tail.resize((start + tail.len()).next_multiple_of(w) - start, 0);
        // 分配地址的节按输出次序，其余（`.riscv.attributes`）跟在后面
        let mut order = img.order.clone();
        order.sort_by_key(|&i| img.outs[i].flags & SHF_ALLOC == 0);
        let shndx_of: HashMap<usize, usize> = order.iter().enumerate().map(|(k, &i)| (i, k + 1)).collect();

        // .symtab / .strtab / .shstrtab
        let mut strtab = vec![0u8];
        let mut symtab = vec![0u8; if c64 { 24 } else { 16 }];
        let mut names: Vec<(&str, SymAddr)> = self.syms.iter().zip(&img.globals).filter_map(|(g, a)| Some((g.name, (*a)?))).collect();
        names.extend(img.extra.iter().map(|(n, a)| (n.as_str(), *a)));
        names.sort_unstable_by_key(|(n, _)| *n);
        for (n, SymAddr { addr, out: sec, kind, size }) in names {
            let name = strtab.len() as u64;
            strtab.extend_from_slice(n.as_bytes());
            strtab.push(0);
            let shndx = sec.map_or(u64::from(SHN_ABS as u16), |o| shndx_of[&o] as u64);
            let info = u64::from(STB_GLOBAL << 4 | (kind & 0xF));
            if c64 {
                le(&mut symtab, name, 4);
                le(&mut symtab, info, 1);
                le(&mut symtab, 0, 1);
                le(&mut symtab, shndx, 2);
                le(&mut symtab, addr, 8);
                le(&mut symtab, size, 8);
            } else {
                le(&mut symtab, name, 4);
                le(&mut symtab, addr, 4);
                le(&mut symtab, size, 4);
                le(&mut symtab, info, 1);
                le(&mut symtab, 0, 1);
                le(&mut symtab, shndx, 2);
            }
        }
        let mut shstr = vec![0u8];
        let mut add_name = |s: &str| {
            let at = shstr.len() as u64;
            shstr.extend_from_slice(s.as_bytes());
            shstr.push(0);
            at
        };
        let mut shdrs = vec![Shdr::new(0, 0, 0, 0)];
        for &i in &order {
            let s = &img.outs[i];
            let kind = if s.nobits { SHT_NOBITS } else { s.kind };
            shdrs.push(Shdr { flags: s.flags, addr: s.addr, align: s.align, entsize: s.entsize.unwrap_or(0), ..Shdr::new(add_name(&s.name), kind, s.offset, s.size) });
        }
        let symtab_idx = shdrs.len() as u32;
        pad(&mut tail);
        let (offset, size) = ((start + tail.len()) as u64, symtab.len() as u64);
        shdrs.push(Shdr { link: symtab_idx + 1, info: 1, align: w as u64, entsize: if c64 { 24 } else { 16 }, ..Shdr::new(add_name(".symtab"), SHT_SYMTAB, offset, size) });
        tail.extend_from_slice(&symtab);
        shdrs.push(Shdr::new(add_name(".strtab"), SHT_STRTAB, (start + tail.len()) as u64, strtab.len() as u64));
        tail.extend_from_slice(&strtab);
        let shstr_name = add_name(".shstrtab");
        shdrs.push(Shdr::new(shstr_name, SHT_STRTAB, (start + tail.len()) as u64, shstr.len() as u64));
        tail.extend_from_slice(&shstr);
        pad(&mut tail);
        let shoff = (start + tail.len()) as u64;
        for h in &shdrs {
            le(&mut tail, h.name, 4);
            le(&mut tail, u64::from(h.kind), 4);
            le(&mut tail, h.flags, w);
            le(&mut tail, h.addr, w);
            le(&mut tail, h.offset, w);
            le(&mut tail, h.size, w);
            le(&mut tail, u64::from(h.link), 4);
            le(&mut tail, u64::from(h.info), 4);
            le(&mut tail, h.align, w);
            le(&mut tail, h.entsize, w);
        }

        // 文件头与程序头
        let phdrs = &img.segments;
        let mut h = vec![0x7F, b'E', b'L', b'F', if c64 { 2 } else { 1 }, 1, 1, a.os_abi()];
        h.resize(16, 0);
        le(&mut h, 2, 2); // ET_EXEC
        le(&mut h, u64::from(a.machine()), 2);
        le(&mut h, 1, 4);
        le(&mut h, entry, w);
        le(&mut h, if c64 { 64 } else { 52 }, w);
        le(&mut h, shoff, w);
        le(&mut h, u64::from(a.flags()), 4);
        le(&mut h, if c64 { 64 } else { 52 }, 2);
        le(&mut h, if c64 { 56 } else { 32 }, 2);
        le(&mut h, phdrs.len() as u64, 2);
        le(&mut h, if c64 { 64 } else { 40 }, 2);
        le(&mut h, shdrs.len() as u64, 2);
        le(&mut h, shdrs.len() as u64 - 1, 2);
        for p in phdrs {
            le(&mut h, u64::from(p.kind), 4);
            if c64 {
                le(&mut h, u64::from(p.flags), 4);
                for v in [p.off, p.addr, p.paddr, p.filesz, p.memsz, p.align] {
                    le(&mut h, v, 8);
                }
            } else {
                for v in [p.off, p.addr, p.paddr, p.filesz, p.memsz] {
                    le(&mut h, v, 4);
                }
                le(&mut h, u64::from(p.flags), 4);
                le(&mut h, p.align, 4);
            }
        }
        // 预留的可能更多（同 lld：删掉的 `PT_PHDR`、空 `PT_LOAD` 仍占位置），空着的填 0
        debug_assert!(h.len() as u64 <= img.headers);
        file[..h.len()].copy_from_slice(&h);
        out.write_all(&file)?;
        out.write_all(&tail)?;
        Ok(())
    }
}

//! 一个 ELF 可重定位目标文件拆成交给代码缓存的块（SPEC 8.5.1 阶段 0：整模块编成 `.o` 写进内存再装入）

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{CodeBlock, CodeReloc};
use crate::elf::{SHF_ALLOC, SHF_TLS, SHN_ABS, SHN_COMMON, SHT_NOBITS, STB_LOCAL, STT_SECTION};
use crate::{ElfFile, TargetError};

const SHF_EXECINSTR: u64 = 0x4;
const EM_RISCV: u16 = 243;
/// RISC-V 里装入时不用管的重定位：`R_RISCV_NONE`、`R_RISCV_ALIGN`（不松弛，对齐用的 nop 照样能跑）、`R_RISCV_RELAX`
const RISCV_IGNORED: [u32; 3] = [0, 43, 51];

/// 输入节放到哪个块
#[derive(Clone, Copy, PartialEq, Eq)]
enum Home {
    Code,
    Data,
}

/// 一个目标文件拆成的块：可执行的节拼成一个代码块，其余分配地址的节（与 COMMON）拼成一个数据块，`.eh_frame` 随代码块。
/// 局部符号与节符号改名为 `前缀 + 编号`（前缀每个模块不同）：代码块里的只在块内用，数据块里的要让代码块够得着，放进对外符号
pub(super) struct ElfModule {
    pub(super) code: CodeBlock,
    pub(super) data: CodeBlock,
}

impl ElfModule {
    /// 拆开 `bytes`（`name` 只用于报错）；`prefix` 用来给局部符号改名，同一个代码缓存里各模块要不同
    pub(super) fn parse(prefix: &str, name: &str, bytes: Vec<u8>) -> Result<Self, TargetError> {
        let f = ElfFile::parse(name, bytes)?;
        let err = |why: String| TargetError::new(format!("JIT：{name}：{why}"));
        if f.header().kind != 1 {
            return Err(err(String::from("不是可重定位目标文件（ET_REL）")));
        }
        let riscv = f.header().machine == EM_RISCV;
        let mut code = CodeBlock { align: 1, ..CodeBlock::default() };
        let mut data = CodeBlock { align: 1, ..CodeBlock::default() };
        // 各节的位置：（块，块内偏移）
        let mut place: Vec<Option<(Home, u64)>> = vec![None; f.sections().len()];
        let mut eh_frame = None;
        for (si, s) in f.sections().iter().enumerate() {
            if s.flags & SHF_ALLOC == 0 {
                continue;
            }
            if s.name == ".eh_frame" {
                if eh_frame.is_some() {
                    return Err(err(String::from("有多个 .eh_frame")));
                }
                eh_frame = Some(si);
                code.eh_frame = f.bytes(si).to_vec();
                continue;
            }
            if s.flags & SHF_TLS != 0 {
                return Err(err(format!("节 {}：JIT 还不支持 TLS", s.name)));
            }
            let home = if s.flags & SHF_EXECINSTR != 0 { Home::Code } else { Home::Data };
            let b = if home == Home::Code { &mut code } else { &mut data };
            let align = s.align.max(1);
            b.align = b.align.max(align);
            let at = (b.bytes.len() as u64).next_multiple_of(align);
            b.bytes.resize(at as usize, 0);
            if s.kind == SHT_NOBITS {
                b.bytes.resize((at + s.size) as usize, 0);
            } else {
                b.bytes.extend_from_slice(f.bytes(si));
            }
            place[si] = Some((home, at));
        }

        // 符号：各符号表下标在块里叫什么
        let mut names: Vec<String> = Vec::with_capacity(f.symbols().len());
        let mut defined: Vec<Option<(Home, u64)>> = Vec::with_capacity(f.symbols().len());
        let mut seen = BTreeSet::new();
        for (i, sym) in f.symbols().iter().enumerate() {
            let shndx = sym.shndx;
            let local = sym.bind == STB_LOCAL;
            let name = if sym.kind == STT_SECTION {
                format!("{prefix}s{shndx}")
            } else if local {
                format!("{prefix}l{i}")
            } else {
                sym.name.clone()
            };
            let at = if shndx == SHN_COMMON {
                // COMMON：st_value 是对齐
                let align = sym.value.max(1);
                data.align = data.align.max(align);
                let at = (data.bytes.len() as u64).next_multiple_of(align);
                data.bytes.resize((at + sym.size) as usize, 0);
                Some((Home::Data, at))
            } else if i == 0 || !sym.defined() {
                None
            } else if shndx == SHN_ABS {
                return Err(err(format!("符号 `{}`：JIT 还不支持绝对符号", sym.name)));
            } else {
                place.get(usize::from(shndx)).copied().flatten().map(|(home, off)| (home, off + sym.value))
            };
            if let Some((home, off)) = at
                && seen.insert(name.clone())
            {
                match (home, local) {
                    (Home::Code, true) => code.locals.push((name.clone(), off)),
                    (Home::Code, false) => code.symbols.push((name.clone(), off)),
                    (Home::Data, _) => data.symbols.push((name.clone(), off)),
                }
            }
            names.push(name);
            defined.push(at);
        }

        // 重定位
        let mut from_data = BTreeSet::new();
        let targets = place.iter().enumerate().filter_map(|(si, p)| p.map(|(home, off)| (si, home, off))).chain(eh_frame.map(|si| (si, Home::Code, u64::MAX)));
        for (si, home, off) in targets {
            for r in f.relocs(si)? {
                if riscv && RISCV_IGNORED.contains(&r.r_type) {
                    continue;
                }
                let addend = r.addend.ok_or_else(|| err(String::from("REL 格式的重定位（addend 在节内容里）JIT 还不支持")))?;
                let sym = r.sym as usize;
                let symbol = names.get(sym).cloned().ok_or_else(|| err(format!("重定位指向不存在的符号 {sym}")))?;
                let eh = off == u64::MAX;
                // 数据或 .eh_frame 以外的地方指向代码块里的局部符号：只有块内看得见，要提成对外符号
                if (home == Home::Data) && matches!(defined.get(sym), Some(Some((Home::Code, _)))) && f.symbols()[sym].bind == STB_LOCAL {
                    from_data.insert(sym);
                }
                let reloc = CodeReloc { offset: if eh { r.offset } else { off + r.offset }, r_type: r.r_type, symbol, addend };
                match (eh, home) {
                    (true, _) => code.eh_relocs.push(reloc),
                    (false, Home::Code) => code.relocs.push(reloc),
                    (false, Home::Data) => data.relocs.push(reloc),
                }
            }
        }
        for sym in from_data {
            if let Some((_, off)) = defined[sym] {
                code.symbols.push((names[sym].clone(), off));
            }
        }
        Ok(Self { code, data })
    }
}

//! uno-opt / uno-mc 共用：目标三元组与 `-march` / `-mabi`（同 clang）定出的机器——它的指令方言（扩展启用 = 注册它的 op）
//! 与 ELF 写出器（含 e_flags）。

// 两个工具各用其中一部分（uno-mc 用 `-mattr` 与读汇编，uno-opt 用 `-march`）
#![allow(dead_code)]
// 架构按特性 `dialect-*` 编进来：没开全时有的变量、兜底分支用不上
#![cfg_attr(not(all(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv")), allow(unused_variables, unreachable_code, unreachable_patterns))]

use mliruno::format::Dialects;
#[cfg(feature = "dialect-aarch64")]
use mliruno::format::dialects::aarch64::Aarch64 as Aarch64Isa;
#[cfg(feature = "dialect-riscv")]
use mliruno::format::dialects::riscv::{Riscv as RiscvIsa, Rv32, Rv64, Xlen};
#[cfg(feature = "dialect-x86")]
use mliruno::format::dialects::x86::{Bits16, Bits32, Bits64, X86};
#[cfg(feature = "dialect-aarch64")]
use mliruno::target::Aarch64;
#[cfg(feature = "dialect-x86")]
use mliruno::target::{I386, X86_64};
use mliruno::target::{ElfWriter, Riscv};

/// 目标机器（只有编进来的架构，见特性 `dialect-*`）
#[derive(Clone, Copy)]
pub enum Machine {
    #[cfg(feature = "dialect-aarch64")]
    Aarch64,
    #[cfg(feature = "dialect-x86")]
    X86_64,
    #[cfg(feature = "dialect-x86")]
    I386 { code16: bool },
    #[cfg(feature = "dialect-riscv")]
    /// `ext`：`-march` 的扩展；`flags`：ELF 的 e_flags（RVC、浮点调用约定）
    Riscv64 { ext: RiscvExt, flags: u32 },
    #[cfg(feature = "dialect-riscv")]
    Riscv32 { ext: RiscvExt, flags: u32 },
}

impl Machine {
    /// RISC-V 换成 `ext` 的扩展（llvm-mc 的 `-mattr`；RVC 随 C），其余不变
    pub fn with_riscv_ext(self, ext: RiscvExt) -> Self {
        let rvc = |flags: u32| if ext.c() { flags | Riscv::RVC } else { flags & !Riscv::RVC };
        match self {
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv64 { flags, .. } => Machine::Riscv64 { ext, flags: rvc(flags) },
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv32 { flags, .. } => Machine::Riscv32 { ext, flags: rvc(flags) },
            m => m,
        }
    }

    /// 三元组只看架构部分；`march` / `mabi` 只对 RISC-V 有意义（缺省 rv64gc / rv32gc，浮点调用约定按 F / D）
    pub fn new(triple: &str, march: Option<&str>, mabi: Option<&str>) -> Result<Self, String> {
        let arch = triple.split('-').next().unwrap_or("");
        #[cfg(feature = "dialect-riscv")]
        let riscv = |default: &str| -> Result<(RiscvExt, u32), String> {
            let m = march.unwrap_or(default);
            let ext = RiscvExt::parse(m);
            let mut flags = if ext.c { Riscv::RVC } else { 0 };
            flags |= match mabi.map(|a| a.trim_start_matches("ilp32").trim_start_matches("lp64")) {
                Some("") => 0,
                Some("f") => Riscv::FLOAT_ABI_SINGLE,
                Some("d") => Riscv::FLOAT_ABI_DOUBLE,
                Some(_) => return Err(format!("不认识的 -mabi={}", mabi.unwrap_or(""))),
                None if ext.d => Riscv::FLOAT_ABI_DOUBLE,
                None if ext.f => Riscv::FLOAT_ABI_SINGLE,
                None => 0,
            };
            Ok((ext, flags))
        };
        Ok(match arch {
            #[cfg(feature = "dialect-aarch64")]
            "aarch64" | "arm64" => Machine::Aarch64,
            #[cfg(feature = "dialect-x86")]
            "x86_64" | "x86-64" | "amd64" => Machine::X86_64,
            #[cfg(feature = "dialect-x86")]
            "i386" | "i486" | "i586" | "i686" | "x86" => Machine::I386 { code16: triple.ends_with("code16") },
            #[cfg(feature = "dialect-riscv")]
            "riscv64" => {
                let (ext, flags) = riscv("rv64gc")?;
                Machine::Riscv64 { ext, flags }
            }
            #[cfg(feature = "dialect-riscv")]
            "riscv32" => {
                let (ext, flags) = riscv("rv32gc")?;
                Machine::Riscv32 { ext, flags }
            }
            _ => return Err(format!("不支持的目标 `{triple}`（或没编进来，见特性 dialect-*）")),
        })
    }

    /// 汇编 / 机器指令方言的命名空间
    pub fn ns(self) -> &'static str {
        match self {
            #[cfg(feature = "dialect-aarch64")]
            Machine::Aarch64 => "aarch64",
            #[cfg(feature = "dialect-x86")]
            Machine::X86_64 | Machine::I386 { .. } => "x86",
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv64 { .. } | Machine::Riscv32 { .. } => "riscv",
        }
    }

    /// 汇编里的行注释符
    pub fn comment(self) -> &'static str {
        match self {
            #[cfg(feature = "dialect-aarch64")]
            Machine::Aarch64 => "//",
            _ => "#",
        }
    }

    /// 登记这台机器的指令方言（只注册启用的扩展）
    pub fn add_dialect(self, d: &mut Dialects) {
        match self {
            #[cfg(feature = "dialect-aarch64")]
            Machine::Aarch64 => d.add(Aarch64Isa::default()),
            #[cfg(feature = "dialect-x86")]
            Machine::X86_64 => d.add(X86::<Bits64>::default()),
            #[cfg(feature = "dialect-x86")]
            Machine::I386 { code16: true } => d.add(X86::<Bits16>::default()),
            #[cfg(feature = "dialect-x86")]
            Machine::I386 { code16: false } => d.add(X86::<Bits32>::default()),
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv64 { ext, .. } => d.add(ext.dialect::<Rv64>()),
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv32 { ext, .. } => d.add(ext.dialect::<Rv32>()),
        }
    }

    /// 写 ELF 目标文件的写出器
    pub fn writer(self) -> ElfWriter {
        match self {
            #[cfg(feature = "dialect-aarch64")]
            Machine::Aarch64 => ElfWriter::new(Aarch64::new().into()),
            #[cfg(feature = "dialect-x86")]
            Machine::X86_64 => ElfWriter::new(X86_64.into()),
            #[cfg(feature = "dialect-x86")]
            Machine::I386 { .. } => ElfWriter::new(I386.into()),
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv64 { flags, .. } => ElfWriter::new(Riscv::rv64(flags).into()),
            #[cfg(feature = "dialect-riscv")]
            Machine::Riscv32 { flags, .. } => ElfWriter::new(Riscv::rv32(flags).into()),
        }
    }
}

/// RISC-V 里与注册有关的扩展
#[derive(Clone, Copy, Default)]
pub struct RiscvExt {
    c: bool,
    f: bool,
    d: bool,
    q: bool,
    zba: bool,
    zbb: bool,
    zbs: bool,
    zicond: bool,
    zfh: bool,
    zfa: bool,
}

impl RiscvExt {
    /// `-march=`：`rv64gc`、`rv32imafdc_zba_zbb` 等；`g` = `imafd`，`b` = `zba_zbb_zbs`
    pub fn parse(march: &str) -> Self {
        let mut e = Self::default();
        let rest = march.trim_start_matches("rv64").trim_start_matches("rv32");
        let mut parts = rest.split('_');
        for ch in parts.next().unwrap_or("").chars() {
            match ch {
                'g' => {
                    e.f = true;
                    e.d = true;
                }
                'b' => {
                    e.zba = true;
                    e.zbb = true;
                    e.zbs = true;
                }
                c => e.set(&c.to_string()),
            }
        }
        for z in parts {
            e.set(z);
        }
        e
    }

    /// llvm-mc 的 `-mattr=+c,+zbb`：只认得的生效
    pub fn from_mattr(mattr: &[String]) -> Self {
        let mut e = Self::default();
        for a in mattr {
            if let Some(f) = a.strip_prefix('+') {
                e.set(f);
            }
        }
        e
    }

    /// 是否启用 C（压缩指令；ELF e_flags 的 RVC）
    pub fn c(self) -> bool {
        self.c
    }

    fn set(&mut self, name: &str) {
        match name {
            "c" => self.c = true,
            "f" => self.f = true,
            "d" => self.d = true,
            "q" => self.q = true,
            "zba" => self.zba = true,
            "zbb" => self.zbb = true,
            "zbs" => self.zbs = true,
            "zicond" => self.zicond = true,
            "zfh" => self.zfh = true,
            "zfa" => self.zfa = true,
            _ => {}
        }
    }

    /// 按扩展注册的 riscv 方言（XLEN 独有的部分由 `X` 定）
    #[cfg(feature = "dialect-riscv")]
    pub fn dialect<X: Xlen>(self) -> RiscvIsa<X> {
        let mut rv = RiscvIsa::<X>::default();
        if self.c {
            rv.register_c();
        }
        if self.zba {
            rv.register_zba();
        }
        if self.zbb {
            rv.register_zbb();
        }
        if self.zbs {
            rv.register_zbs();
        }
        if self.zicond {
            rv.register_zicond();
        }
        if self.zfh {
            rv.register_zfh();
        }
        if self.q {
            rv.register_q();
        }
        if self.zfa {
            rv.register_zfa();
            if self.zfh {
                rv.register_zfa_h();
            }
            if self.q {
                rv.register_zfa_q();
            }
        }
        rv
    }
}

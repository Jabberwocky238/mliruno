//! `uno-ld`：对应 ld.lld 的静态链接器。输入 `.o` / `.a`，经 mlirtarget 的 `Linker` 写出 ELF 可执行文件；
//! 不调外部链接器，也不自动加 crt / libc（需要时把 `crt1.o`、`libc.a` 等作为输入或用 `-l` 给出）。
//!
//! 架构取自 `-m <仿真名>`，否则取第一个 `.o` 的 `e_machine` / `EI_CLASS`；RISC-V 的 ELF 标志（浮点调用约定、RVC 等）取自第一个 `.o`。
//! 选项照 ld.lld，`-l` 与输入文件按命令行顺序参与链接。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use core::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::target::{Aarch64, I386, Linker, OsFile, Riscv, Target, X86_64};

const HELP: &str = "用法：uno-ld [选项] <输入...>

选项：
  -o <文件>              输出文件（缺省 a.out）
  -e <符号>, --entry=<符号>
                         入口符号
  -T <脚本>, --script=<脚本>
                         链接脚本
  -L <目录>              库搜索目录
  -l <名字>              链接 lib<名字>.a（在 -L 目录里找）
  -m <仿真名>            aarch64linux、elf_x86_64、elf_i386、elf64lriscv、elf32lriscv
  --relax、--no-relax    链接松弛（缺省开，同 ld.lld）
  -static、-nostdlib     总是如此，接受后忽略
  --help                 显示帮助

输入：.o（ELF 可重定位目标文件）、.a（GNU ar 静态库）";

/// 一个输入：文件，或 `-l` 给出的库名（保持命令行顺序）
enum Input {
    File(PathBuf),
    Lib(String),
}

/// 命令行
struct Options {
    output: PathBuf,
    entry: Option<String>,
    script: Option<PathBuf>,
    lib_dirs: Vec<PathBuf>,
    emulation: Option<String>,
    relax: bool,
    inputs: Vec<Input>,
}

impl Options {
    fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut o = Options { output: PathBuf::from("a.out"), entry: None, script: None, lib_dirs: Vec::new(), emulation: None, relax: true, inputs: Vec::new() };
        let mut it = args.iter();
        let value = |it: &mut std::slice::Iter<'_, String>, opt: &str| it.next().cloned().ok_or_else(|| format!("{opt} 缺少参数"));
        while let Some(a) = it.next() {
            match a.as_str() {
                "--help" | "-help" => return Ok(None),
                "-o" => o.output = value(&mut it, "-o")?.into(),
                "-e" | "--entry" => o.entry = Some(value(&mut it, "-e")?),
                "-T" | "--script" => o.script = Some(value(&mut it, "-T")?.into()),
                "-L" | "--library-path" => o.lib_dirs.push(value(&mut it, "-L")?.into()),
                "-l" | "--library" => o.inputs.push(Input::Lib(value(&mut it, "-l")?)),
                "-m" => o.emulation = Some(value(&mut it, "-m")?),
                "--relax" => o.relax = true,
                "--no-relax" => o.relax = false,
                "-static" | "-nostdlib" | "--static" => {}
                _ if a.starts_with("--entry=") => o.entry = Some(a["--entry=".len()..].to_string()),
                _ if a.starts_with("--script=") => o.script = Some(a["--script=".len()..].into()),
                _ if a.starts_with("--library-path=") => o.lib_dirs.push(a["--library-path=".len()..].into()),
                _ if a.starts_with("--library=") => o.inputs.push(Input::Lib(a["--library=".len()..].to_string())),
                _ if a.starts_with("-o") && a.len() > 2 => o.output = a[2..].into(),
                _ if a.starts_with("-e") && a.len() > 2 => o.entry = Some(a[2..].to_string()),
                _ if a.starts_with("-T") && a.len() > 2 => o.script = Some(a[2..].into()),
                _ if a.starts_with("-L") && a.len() > 2 => o.lib_dirs.push(a[2..].into()),
                _ if a.starts_with("-l") && a.len() > 2 => o.inputs.push(Input::Lib(a[2..].to_string())),
                _ if a.starts_with("-m") && a.len() > 2 => o.emulation = Some(a[2..].to_string()),
                _ if a.starts_with('-') && a.len() > 1 => return Err(format!("不认识的选项 `{a}`")),
                _ => o.inputs.push(Input::File(a.into())),
            }
        }
        if o.inputs.is_empty() {
            return Err("没有输入文件".to_string());
        }
        Ok(Some(o))
    }
}

/// 目标架构
#[derive(Clone, Copy)]
enum Arch {
    Aarch64,
    X86_64,
    I386,
    Riscv64,
    Riscv32,
}

impl Arch {
    /// `-m` 的仿真名
    fn from_emulation(m: &str) -> Result<Self, String> {
        Ok(match m {
            "aarch64linux" | "aarch64elf" => Arch::Aarch64,
            "elf_x86_64" => Arch::X86_64,
            "elf_i386" => Arch::I386,
            "elf64lriscv" => Arch::Riscv64,
            "elf32lriscv" => Arch::Riscv32,
            _ => return Err(format!("不支持的仿真 `-m {m}`")),
        })
    }

    /// ELF 头的 `EI_CLASS` 与 `e_machine`
    fn from_elf(name: &Path, head: &Head) -> Result<Self, String> {
        Ok(match (head.machine, head.class64) {
            (183, true) => Arch::Aarch64,
            (62, true) => Arch::X86_64,
            (3, false) => Arch::I386,
            (243, true) => Arch::Riscv64,
            (243, false) => Arch::Riscv32,
            (m, c) => return Err(format!("{}: 不支持的架构（e_machine {m}，{} 位）", name.display(), if c { 64 } else { 32 })),
        })
    }

    fn linker(self, flags: u32) -> Linker {
        match self {
            Arch::Aarch64 => Linker::new(Aarch64::new()),
            Arch::X86_64 => Linker::new(X86_64),
            Arch::I386 => Linker::new(I386),
            Arch::Riscv64 => Linker::new(Riscv::rv64(flags)),
            Arch::Riscv32 => Linker::new(Riscv::rv32(flags)),
        }
    }
}

/// ELF 头里选架构用到的字段
struct Head {
    class64: bool,
    machine: u16,
    flags: u32,
}

impl Head {
    /// 只看 ELF 头（小端），不是 ELF 返回 `None`
    fn read(d: &[u8]) -> Option<Self> {
        if d.get(..4) != Some(b"\x7FELF") || d.get(5) != Some(&1) {
            return None;
        }
        let class64 = *d.get(4)? == 2;
        let u16_at = |at: usize| d.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        let u32_at = |at: usize| d.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        Some(Head { class64, machine: u16_at(18)?, flags: u32_at(if class64 { 48 } else { 36 })? })
    }
}

fn ext(path: &Path) -> &str {
    path.extension().and_then(|e| e.to_str()).unwrap_or("")
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))
}

/// `-l名字` → 在 `-L` 目录里找 `lib名字.a`
fn find_lib(dirs: &[PathBuf], name: &str) -> Result<PathBuf, String> {
    dirs.iter()
        .map(|d| d.join(format!("lib{name}.a")))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("找不到 -l{name}（lib{name}.a，搜索目录：{}）", dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")))
}

fn run(o: &Options) -> Result<(), String> {
    // 输入按命令行顺序读进来；`.o` 与 `.a` 之外的文件按内容判断
    let mut files = Vec::with_capacity(o.inputs.len());
    for input in &o.inputs {
        let path = match input {
            Input::Lib(name) => find_lib(&o.lib_dirs, name)?,
            Input::File(p) => p.clone(),
        };
        let bytes = read(&path)?;
        let archive = bytes.starts_with(b"!<arch>\n");
        if !archive && Head::read(&bytes).is_none() {
            return Err(format!("{}: 既不是 ELF 目标文件也不是 ar 静态库（.{}）", path.display(), ext(&path)));
        }
        files.push((path, bytes, archive));
    }

    let first = files.iter().find(|(_, _, archive)| !archive).and_then(|(p, b, _)| Head::read(b).map(|h| (p, h)));
    let arch = match (&o.emulation, &first) {
        (Some(m), _) => Arch::from_emulation(m)?,
        (None, Some((p, h))) => Arch::from_elf(p, h)?,
        (None, None) => return Err("输入里没有目标文件，用 -m 指定架构".to_string()),
    };
    let mut linker = arch.linker(first.map_or(0, |(_, h)| h.flags));

    for (path, bytes, archive) in files {
        let name = path.display().to_string();
        if archive {
            linker.add_archive(&name, &bytes).map(|_| ())
        } else {
            linker.add_elf(&name, bytes).map(|_| ())
        }
        .map_err(|e| format!("{name}: {e}"))?;
    }
    linker.relax(o.relax);
    if let Some(e) = &o.entry {
        linker.entry(e);
    }
    if let Some(p) = &o.script {
        let text = fs::read_to_string(p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
        linker.script(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let mut out = OsFile::create(&o.output).map_err(|e| format!("写 {} 失败：{e}", o.output.display()))?;
    linker.emit(&mut out, &MultiThreadExecutor::from(NonZeroUsize::MIN)).map_err(|e| format!("链接失败：{e}"))?;
    drop(out);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&o.output, fs::Permissions::from_mode(0o755)).map_err(|e| format!("设置 {} 权限失败：{e}", o.output.display()))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = match Options::parse(&args) {
        Ok(Some(o)) => o,
        Ok(None) => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("uno-ld: error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match run(&o) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("uno-ld: error: {e}");
            ExitCode::FAILURE
        }
    }
}

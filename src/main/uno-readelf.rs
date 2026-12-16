//! `uno-readelf`：对应 llvm-readelf（GNU 风格输出）。只读 ELF，不依赖其他成员 crate。
//!
//! 选项见 `uno-readelf --help`（clap 解析，单字母选项可连写，如 `-hS`）。支持 ELF32 / ELF64、小端 / 大端。

use std::fs;
use std::process::ExitCode;

use clap::{ArgAction, Parser};
use mliruno::target::ElfFile;

/// 命令行（`-h` 是文件头，同 llvm-readelf；帮助只有 `--help`）
#[derive(Parser)]
#[command(name = "uno-readelf", about = "显示 ELF 文件的内容（对应 llvm-readelf）", disable_help_flag = true)]
#[command(group = clap::ArgGroup::new("what").multiple(true).required(true).args(["file_header", "program_headers", "sections", "symbols", "relocs", "section_groups", "headers", "all", "hex"]))]
struct Cli {
    /// 文件头
    #[arg(short = 'h', long)]
    file_header: bool,
    /// 程序头与节→段映射
    #[arg(short = 'l', long, visible_alias = "segments")]
    program_headers: bool,
    /// 节头表
    #[arg(short = 'S', long = "section-headers", visible_alias = "sections")]
    sections: bool,
    /// 符号表（.symtab 与 .dynsym）
    #[arg(short = 's', long, visible_alias = "syms")]
    symbols: bool,
    /// 重定位
    #[arg(short = 'r', long, visible_alias = "relocations")]
    relocs: bool,
    /// 等于 -h -l -S
    #[arg(short = 'e', long)]
    headers: bool,
    /// 等于 -h -l -S -s -r
    #[arg(short = 'a', long)]
    all: bool,
    /// 节组（COMDAT 等）
    #[arg(short = 'g', long)]
    section_groups: bool,
    /// 按节名或编号做十六进制转储（可多次）
    #[arg(short = 'x', long = "hex-dump", value_name = "节")]
    hex: Vec<String>,
    /// 显示帮助
    #[arg(long, action = ArgAction::Help)]
    help: Option<bool>,
    /// 输入文件
    #[arg(required = true)]
    files: Vec<String>,
}

/// 要显示的内容（展开 `-e` / `-a`）
struct Show {
    file_header: bool,
    program_headers: bool,
    sections: bool,
    symbols: bool,
    relocs: bool,
    groups: bool,
    /// aarch64 的内存标签信息（只在 `-a` 时）
    memtag: bool,
    hex: Vec<String>,
}

impl From<&Cli> for Show {
    fn from(c: &Cli) -> Self {
        let headers = c.headers || c.all;
        Show {
            file_header: c.file_header || headers,
            program_headers: c.program_headers || headers,
            sections: c.sections || headers,
            symbols: c.symbols || c.all,
            relocs: c.relocs || c.all,
            groups: c.section_groups || c.all,
            memtag: c.all,
            hex: c.hex.clone(),
        }
    }
}

fn dump(show: &Show, path: &str, many: bool) -> Result<(), String> {
    let data = fs::read(path).map_err(|e| format!("'{path}': {e}"))?;
    let e = ElfFile::parse(path, data).map_err(|m| m.to_string())?;
    let mut out = String::new();
    if many {
        out.push('\n');
        out.push_str(&format!("File: {path}\n"));
    }
    let r = parts(show, &e, &mut out);
    print!("{out}");
    r?;
    // 先统一报告找不到的节，再依次转储（同 llvm-readelf）
    let found: Vec<usize> = show
        .hex
        .iter()
        .filter_map(|h| {
            let i = e.readelf_find_section(h);
            if i.is_none() {
                eprintln!("uno-readelf: warning: '{path}': could not find section '{h}'");
            }
            i
        })
        .collect();
    for i in found {
        let mut out = String::new();
        let r = e.readelf_hex(i, &mut out);
        print!("{out}");
        r?;
    }
    Ok(())
}

/// `-x` 之前的各部分，按选项依次写进 `out`
fn parts(show: &Show, e: &ElfFile, out: &mut String) -> Result<(), String> {
    if show.file_header {
        e.readelf_file_header(out);
    }
    if show.sections {
        e.readelf_sections(out);
    }
    if show.program_headers {
        e.readelf_segments(out)?;
    }
    if show.relocs {
        e.readelf_relocs(out)?;
    }
    if show.symbols {
        e.readelf_symbols(out)?;
    }
    if show.groups {
        e.readelf_groups(out)?;
    }
    if show.memtag {
        e.readelf_memtag(out);
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let show = Show::from(&cli);
    let mut code = ExitCode::SUCCESS;
    for f in &cli.files {
        if let Err(e) = dump(&show, f, cli.files.len() > 1) {
            eprintln!("uno-readelf: error: {e}");
            code = ExitCode::FAILURE;
        }
    }
    code
}

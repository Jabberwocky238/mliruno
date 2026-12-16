//! 内联汇编（`asm!`）的寄存器辅助（翻译见 fnbuild.rs 的 `inline_asm`）：翻成 `llvm.inline_asm`，模板里的操作数换成具体的物理寄存器，约束写成
//! `={reg}`（结果，依次）、`{reg}`（操作数，依次），由选指令（`convert-llvm-to-aarch64` / `convert-llvm-to-x86` 的 `asm.rs`）读成指令。
//!
//! - aarch64：寄存器类 `reg`（从 x9–x13、x15、x0–x7 依次取）、`vreg`（v16–v31）、`vreg_low16`（v0–v7），以及显式寄存器；
//!   修饰符 `w` / `x`、`b` / `h` / `s` / `d` / `q` / `v`。
//! - x86-64（Intel 语法）：寄存器类 `reg`（rax、rcx、rdx、rsi、rdi、r8–r11 依次取）、`reg_abcd` / `reg_byte`（rax–rbx）、`xmm_reg`（xmm0–xmm15），
//!   以及显式寄存器；修饰符 `r` / `e` / `x` / `l`（通用寄存器，不写时按操作数的大小，同 LLVM）、`x` / `y` / `z`（向量寄存器）。
//!
//! `const`、`sym` 操作数照原样写进模板。不做：`label` 操作数、`preg`、AT&T 语法、其他寄存器类与架构。
//! `out(..) _`（只声明改写）也作为结果，丢掉不用，好让寄存器分配知道它被改写。
//! 模板只有注释的（编译器屏障）不发指令，任何架构都行：inout 的值原样写回。

use mliruno::format::Reg as _;
use mliruno::format::dialects::x86::{Gpr, Size, VecWidth, Vreg};
use rustc_ast::InlineAsmTemplatePiece;

/// 寄存器：（是否浮点 / 向量寄存器，编号）
pub(crate) type Reg = (bool, u8);

/// 支持内联汇编的架构
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AsmArch {
    Aarch64,
    X86,
}

impl AsmArch {
    /// 目标架构 `a`；不支持内联汇编的为 `None`
    pub(crate) fn of(a: &rustc_target::spec::Arch) -> Option<Self> {
        match a {
            rustc_target::spec::Arch::AArch64 => Some(Self::Aarch64),
            rustc_target::spec::Arch::X86_64 => Some(Self::X86),
            _ => None,
        }
    }

    /// `reg` 类依次取的通用寄存器。aarch64 避开 x14（寄存器分配用它现算大偏移）、x16–x18、帧指针、链接寄存器；
    /// x86 只取调用者保存的（rbx、rbp、r12–r15 被调用者保存，rsp 是栈指针）
    pub(crate) fn gp_pool(self) -> &'static [u8] {
        match self {
            Self::Aarch64 => &[9, 10, 11, 12, 13, 15, 0, 1, 2, 3, 4, 5, 6, 7],
            Self::X86 => &[0, 1, 2, 6, 7, 8, 9, 10, 11],
        }
    }

    /// 显式寄存器名（aarch64 的 `x0` / `w0` / `v0` / `d0` ……，x86 的 `ax` / `r8` / `xmm0` ……）的号
    pub(crate) fn named(self, name: &str) -> Option<Reg> {
        match self {
            Self::Aarch64 => {
                let (c, n) = name.split_at(1);
                let n: u8 = n.parse().ok().filter(|&n| n <= 31)?;
                match c {
                    "x" | "w" => Some((false, n)),
                    "v" | "q" | "d" | "s" | "h" | "b" => Some((true, n)),
                    _ => None,
                }
            }
            Self::X86 => match Gpr::from_asm(name) {
                Some(g) => g.num.map(|n| (false, n)),
                None => Vreg::from_asm(name).and_then(|v| v.num).map(|n| (true, n)),
            },
        }
    }

    /// 模板里的写法；`bytes`：操作数的大小（x86 的通用寄存器不写修饰符时按它取宽度，同 LLVM）
    pub(crate) fn spell(self, r: Reg, modifier: Option<char>, bytes: u64) -> Option<String> {
        let (fp, n) = r;
        Some(match (self, fp, modifier) {
            (Self::Aarch64, false, None | Some('x')) => format!("x{n}"),
            (Self::Aarch64, false, Some('w')) => format!("w{n}"),
            (Self::Aarch64, true, None) => format!("v{n}"),
            (Self::Aarch64, true, Some(c @ ('b' | 'h' | 's' | 'd' | 'q' | 'v'))) => format!("{c}{n}"),
            (Self::X86, false, m) => {
                let size = match m {
                    Some('r') => Size::Q,
                    Some('e') => Size::D,
                    Some('x') => Size::W,
                    Some('l') => Size::B,
                    None => match bytes {
                        1 => Size::B,
                        2 => Size::W,
                        4 => Size::D,
                        _ => Size::Q,
                    },
                    _ => return None,
                };
                Gpr { size, num: Some(n) }.asm_name()?
            }
            (Self::X86, true, m) => {
                let width = match m {
                    None | Some('x') => VecWidth::X,
                    Some('y') => VecWidth::Y,
                    Some('z') => VecWidth::Z,
                    _ => return None,
                };
                Vreg::new(width, n).asm_name()?
            }
            _ => return None,
        })
    }

    /// 约束里的写法（只看号：aarch64 通用寄存器写 `x`、浮点 / 向量寄存器写 `v`；x86 写 64 位的通用寄存器名、`xmm`）
    pub(crate) fn constraint(self, r: Reg) -> String {
        match (self, r.0) {
            (Self::Aarch64, false) => format!("x{}", r.1),
            (Self::Aarch64, true) => format!("v{}", r.1),
            (Self::X86, false) => Gpr::q(r.1).asm_name().unwrap_or_default(),
            (Self::X86, true) => format!("xmm{}", r.1),
        }
    }
}

/// 模板去掉注释（`/* … */`、`//` 到行尾）后只剩空白
pub(crate) fn is_empty_template(template: &[InlineAsmTemplatePiece]) -> bool {
    let text: String = template
        .iter()
        .map(|p| match p {
            InlineAsmTemplatePiece::String(s) => s.to_string(),
            InlineAsmTemplatePiece::Placeholder { .. } => "x".into(),
        })
        .collect();
    let mut rest = text.as_str();
    loop {
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix("/*") {
            let Some(end) = r.find("*/") else { return false };
            rest = &r[end + 2..];
        } else if let Some(r) = rest.strip_prefix("//") {
            rest = r.find('\n').map_or("", |i| &r[i..]);
        } else {
            return rest.is_empty();
        }
    }
}

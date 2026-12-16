//! 内联汇编（`asm!`）：翻成 `llvm.inline_asm`，模板里的操作数换成具体的物理寄存器，约束写成
//! `={reg}`（结果，依次）、`{reg}`（操作数，依次），由选指令（`convert-llvm-to-aarch64` 的 `asm.rs`）读成指令。
//!
//! 只做 aarch64：寄存器类 `reg`（从 x9–x13、x15、x0–x7 依次取）、`vreg`（v16–v31）、`vreg_low16`（v0–v7），以及
//! 显式寄存器；修饰符 `w` / `x`、`b` / `h` / `s` / `d` / `q` / `v`；`const`、`sym` 操作数照原样写进模板。
//! 不做：`label` 操作数、`preg`、其他架构。`out(..) _`（只声明改写）也作为结果，丢掉不用，好让寄存器分配知道它被改写。
//! 模板只有注释的（编译器屏障）不发指令，任何架构都行：inout 的值原样写回。

use rustc_ast::{InlineAsmOptions, InlineAsmTemplatePiece};
use rustc_middle::mir::{self, BasicBlock, InlineAsmOperand};
use rustc_middle::ty::layout::HasTypingEnv;
use rustc_middle::ty::{self, Instance};
use rustc_target::asm::{AArch64InlineAsmRegClass as A, InlineAsmRegClass, InlineAsmRegOrRegClass};
use rustc_target::spec::Arch;

use super::{FnCx, R, Repr, Val};

/// 寄存器：（是否浮点 / 向量寄存器，编号）
pub(crate) type Reg = (bool, u8);

/// `reg` 类依次取的通用寄存器（避开 x14：寄存器分配用它现算大偏移；x16–x18、帧指针、链接寄存器）
pub(crate) const GP_POOL: [u8; 14] = [9, 10, 11, 12, 13, 15, 0, 1, 2, 3, 4, 5, 6, 7];

/// 显式寄存器名 `x0` / `w0` / `v0` / `d0` …… 的号
pub(crate) fn named(name: &str) -> Option<Reg> {
    let (c, n) = name.split_at(1);
    let n: u8 = n.parse().ok().filter(|&n| n <= 31)?;
    match c {
        "x" | "w" => Some((false, n)),
        "v" | "q" | "d" | "s" | "h" | "b" => Some((true, n)),
        _ => None,
    }
}

/// 模板里的写法
pub(crate) fn spell(r: Reg, modifier: Option<char>) -> Option<String> {
    let (fp, n) = r;
    Some(match (fp, modifier) {
        (false, None | Some('x')) => format!("x{n}"),
        (false, Some('w')) => format!("w{n}"),
        (true, None) => format!("v{n}"),
        (true, Some(c @ ('b' | 'h' | 's' | 'd' | 'q' | 'v'))) => format!("{c}{n}"),
        _ => return None,
    })
}

/// 约束里的写法（只看号：通用寄存器写 `x`，浮点 / 向量寄存器写 `v`）
pub(crate) fn constraint(r: Reg) -> String {
    if r.0 { format!("v{}", r.1) } else { format!("x{}", r.1) }
}

/// MLIR 字符串字面量
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\22"),
            '\\' => out.push_str("\\5C"),
            '\n' => out.push_str("\\0A"),
            '\t' => out.push_str("\\09"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl<'a, 'tcx> FnCx<'a, 'tcx> {
    /// `const` 操作数：整数常量的十进制写法
    fn asm_const(&mut self, value: &mir::ConstOperand<'tcx>) -> R<String> {
        let cv = self.mono(value.const_);
        let ty = cv.ty();
        let Ok(val) = cv.eval(self.cx.tcx, self.cx.typing_env(), value.span) else { return self.unsupported("求值失败的常量") };
        let Some(si) = val.try_to_scalar().and_then(|s| s.try_to_scalar_int().ok()) else { return self.unsupported("内联汇编的 const 不是整数") };
        let size = si.size();
        Ok(if ty.is_signed() { si.to_int(size).to_string() } else { si.to_uint(size).to_string() })
    }

    pub(super) fn inline_asm(
        &mut self,
        template: &[InlineAsmTemplatePiece],
        operands: &[InlineAsmOperand<'tcx>],
        options: InlineAsmOptions,
        targets: &[BasicBlock],
    ) -> R<()> {
        // 模板里只有注释（`asm!("/*{0}*/", inout(reg) x)` 这类编译器屏障）：不发指令，inout 原样传过去
        if is_empty_template(template) {
            for o in operands {
                if let InlineAsmOperand::InOut { in_value, out_place: Some(p), .. } = o {
                    let v = self.operand(in_value)?;
                    let (dpv, dl) = self.place(*p)?;
                    self.store(v, dpv.addr.as_deref(), dl)?;
                }
            }
            match targets.first() {
                Some(&bb) if !options.contains(InlineAsmOptions::NORETURN) => self.br(bb),
                _ => self.emit_void("llvm.unreachable".into()),
            }
            return Ok(());
        }
        if self.cx.tcx.sess.target.arch != Arch::AArch64 {
            return self.unsupported("内联汇编（目前只做 aarch64）");
        }
        // 先收显式寄存器，寄存器类再从剩下的里取
        let explicit: Vec<Reg> = operands
            .iter()
            .filter_map(|o| match o {
                InlineAsmOperand::In { reg: InlineAsmRegOrRegClass::Reg(r), .. }
                | InlineAsmOperand::Out { reg: InlineAsmRegOrRegClass::Reg(r), .. }
                | InlineAsmOperand::InOut { reg: InlineAsmRegOrRegClass::Reg(r), .. } => named(&r.name()),
                _ => None,
            })
            .collect();
        let mut gp = GP_POOL.iter().copied().filter(|n| !explicit.contains(&(false, *n)));
        let mut fp = (16u8..32).filter(|n| !explicit.contains(&(true, *n)));
        let mut fp_low = (0u8..8).filter(|n| !explicit.contains(&(true, *n)));
        let mut regs: Vec<Option<Reg>> = Vec::with_capacity(operands.len());
        for o in operands {
            let reg = match o {
                InlineAsmOperand::In { reg, .. } | InlineAsmOperand::Out { reg, .. } | InlineAsmOperand::InOut { reg, .. } => reg,
                InlineAsmOperand::Label { .. } => return self.unsupported("内联汇编的 label 操作数"),
                _ => {
                    regs.push(None);
                    continue;
                }
            };
            let r = match reg {
                InlineAsmRegOrRegClass::Reg(r) => named(&r.name()),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::reg)) => gp.next().map(|n| (false, n)),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::vreg)) => fp.next().map(|n| (true, n)),
                InlineAsmRegOrRegClass::RegClass(InlineAsmRegClass::AArch64(A::vreg_low16)) => fp_low.next().map(|n| (true, n)),
                InlineAsmRegOrRegClass::RegClass(c) => return self.unsupported(format!("内联汇编的寄存器类 `{}`", c.name())),
            };
            let Some(r) = r else { return self.unsupported("内联汇编的寄存器不够用或认不出") };
            regs.push(Some(r));
        }
        // 模板
        let mut text = String::new();
        for piece in template {
            match piece {
                InlineAsmTemplatePiece::String(s) => text.push_str(s),
                InlineAsmTemplatePiece::Placeholder { operand_idx, modifier, .. } => match (&operands[*operand_idx], regs[*operand_idx]) {
                    (_, Some(r)) => {
                        let Some(s) = spell(r, *modifier) else { return self.unsupported(format!("内联汇编的修饰符 `{modifier:?}`")) };
                        text.push_str(&s);
                    }
                    (InlineAsmOperand::Const { value }, None) => {
                        let s = self.asm_const(value)?;
                        text.push_str(&s);
                    }
                    (InlineAsmOperand::SymFn { value }, None) => {
                        let ty = self.mono(value.const_).ty();
                        let ty::FnDef(def_id, gargs) = *ty.kind() else { return self.unsupported("内联汇编的 sym 不是函数") };
                        let gargs = gargs.no_bound_vars().expect("单态化后无绑定变量");
                        let inst = Instance::expect_resolve(self.cx.tcx, self.cx.typing_env(), def_id, gargs, self.span);
                        text.push_str(self.cx.tcx.symbol_name(inst).name);
                    }
                    (InlineAsmOperand::SymStatic { def_id }, None) => {
                        text.push_str(self.cx.tcx.symbol_name(Instance::mono(self.cx.tcx, *def_id)).name);
                    }
                    _ => return self.unsupported("内联汇编的操作数"),
                },
            }
        }
        // 操作数与结果
        let (mut ins, mut in_tys, mut in_cons) = (Vec::new(), Vec::new(), Vec::new());
        let (mut outs, mut out_tys, mut out_cons) = (Vec::new(), Vec::new(), Vec::new());
        for (o, r) in operands.iter().zip(&regs) {
            let Some(r) = *r else { continue };
            let (input, output) = match o {
                InlineAsmOperand::In { value, .. } => (Some(value), None),
                InlineAsmOperand::Out { place, .. } => (None, Some(*place)),
                InlineAsmOperand::InOut { in_value, out_place, .. } => (Some(in_value), Some(*out_place)),
                _ => (None, None),
            };
            if let Some(v) = input {
                let l = self.layout(self.operand_ty(v));
                let Repr::Scalar(s) = self.repr(l) else { return self.unsupported("内联汇编的操作数不是标量") };
                in_tys.push(self.imm_ty(s)?);
                ins.push(self.imm(v)?);
                in_cons.push(format!("{{{}}}", constraint(r)));
            }
            if let Some(place) = output {
                let ty = match place {
                    Some(p) => {
                        let (_, l) = self.place(p)?;
                        let Repr::Scalar(s) = self.repr(l) else { return self.unsupported("内联汇编的结果不是标量") };
                        self.imm_ty(s)?
                    }
                    None if r.0 => "f64".to_string(),
                    None => "i64".to_string(),
                };
                outs.push(place);
                out_tys.push(ty);
                out_cons.push(format!("={{{}}}", constraint(r)));
            }
        }
        let cons: Vec<String> = out_cons.into_iter().chain(in_cons).collect();
        let head = format!(
            "llvm.inline_asm has_side_effects {}, {} {} : ({}) -> ",
            quote(&text),
            quote(&cons.join(",")),
            ins.join(", "),
            in_tys.join(", ")
        );
        let results: Vec<String> = match out_tys.len() {
            0 => {
                self.emit_void(format!("{head}()"));
                Vec::new()
            }
            1 => vec![self.emit(format!("{head}{}", out_tys[0]))],
            // 多个结果：`%w:n = ...`，分别是 `%w#i`
            n => {
                let w = self.fresh();
                self.emit_void(format!("{w}:{n} = {head}({})", out_tys.join(", ")));
                (0..n).map(|i| format!("{w}#{i}")).collect()
            }
        };
        for (place, v) in outs.into_iter().zip(results) {
            let Some(p) = place else { continue };
            let (dpv, dl) = self.place(p)?;
            self.store(Val::Imm(v), dpv.addr.as_deref(), dl)?;
        }
        match targets.first() {
            Some(&bb) if !options.contains(InlineAsmOptions::NORETURN) => self.br(bb),
            _ => self.emit_void("llvm.unreachable".into()),
        }
        Ok(())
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

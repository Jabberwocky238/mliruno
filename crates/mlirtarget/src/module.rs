//! 把一个模块里的函数编码成 [`Object`]：每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；
//! 只有声明的成为未定义符号；`sym_visibility = "private"` 的是局部符号。指向符号的 fixup 成为重定位。

use mlircontext::{BlockId, Context};
use mlirformat::dialects::func::FuncOp;
use mlirformat::{Dialects, SsaCfg, Target, print_mc};

use crate::TargetError;
use crate::object::{Binding, Object, Reloc, RelocTarget, SectionKind, SymbolKind};

/// 把块 `body`（模块的函数体，或 `ssa.top()`）里的函数编码成目标文件；函数按 `align` 对齐，空隙填 `fill`
pub fn object_from_module(dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, body: BlockId, align: u64, fill: u8) -> Result<Object, TargetError> {
    let mut obj = Object::new();
    let text = obj.add_section(".text", SectionKind::Text, align);
    for op in ssa.block_ops(body) {
        let Some(f) = ssa.get::<FuncOp>(op) else { continue };
        let binding = if f.sym_visibility.as_deref() == Some("private") { Binding::Local } else { Binding::Global };
        if ssa.blocks(f.body).is_empty() {
            obj.symbol(&f.sym_name);
            continue;
        }
        let (bytes, fixups) = print_mc(dialects, ctx, ssa, f.body).map_err(|e| TargetError::new(alloc::format!("@{}：{e}", f.sym_name)))?.into_parts();
        let base = obj.append(text, &bytes, align, fill);
        obj.define(&f.sym_name, text, base, bytes.len() as u64, binding, SymbolKind::Func);
        for x in fixups {
            let Target::Symbol(name) = &x.target else {
                return Err(TargetError::new(alloc::format!("@{}：跳转到块的 fixup 没有回填", f.sym_name)));
            };
            let op = x.op.ok_or_else(|| TargetError::new("fixup 不知道是哪个 op 登记的"))?;
            let ns = ssa.op(op).dialect();
            let fixup = dialects
                .fixups(ns)
                .and_then(|fx| fx.name(x.kind))
                .ok_or_else(|| TargetError::new(alloc::format!("方言 {ns} 没有给 fixup 种类 {} 起名字", x.kind.0)))?;
            let target = RelocTarget::Symbol(obj.symbol(name));
            obj.add_reloc(
                text,
                Reloc {
                    insn: base + x.insn as u64,
                    len: x.len as u32,
                    at: x.at as u32,
                    fixup,
                    target,
                    addend: x.addend,
                },
            );
        }
    }
    Ok(obj)
}

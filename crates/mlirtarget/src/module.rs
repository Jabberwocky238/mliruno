//! 把一个模块编码成 [`Object`]：
//! - 每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；只有声明的成为未定义符号；
//!   `sym_visibility = "private"` 的是局部符号。指向符号的 fixup 成为重定位。
//! - 定义全局数据的 op（行为 [`GlobalData`](crate::GlobalData)，查构建器保存的 [`DataTable`]）进 `.data` / `.rodata` / `.bss`
//!   或指定的节，成为对象符号；数据里的地址成为 `abs64` / `abs32` 重定位。
//! - 其他 op 报错。

use alloc::format;

use mlircontext::{BlockId, Context};
use mlirformat::dialects::func::FuncOp;
use mlirformat::{Dialects, SsaCfg, Target, print_mc};

use crate::data::{DataTable, Global, Init};
use crate::object::{Binding, Layout, Object, Reloc, RelocTarget, SectionKind, SymbolKind};
use crate::TargetError;

/// 模块 → [`Object`] 的构建器；保存"全局数据"的注册表，外部可再登记自己方言的 op
pub struct ObjectBuilder {
    data: DataTable,
}

impl Default for ObjectBuilder {
    /// 登记了上游方言全部实现
    fn default() -> Self {
        Self { data: DataTable::upstream() }
    }
}

impl ObjectBuilder {
    /// 同 [`Default`]
    pub fn new() -> Self {
        Self::default()
    }

    /// "全局数据"的注册表
    pub fn data_mut(&mut self) -> &mut DataTable {
        &mut self.data
    }

    /// 把块 `body`（模块的函数体，或 `ssa.top()`）里的函数与全局数据编码成目标文件
    pub fn build(&self, dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, body: BlockId, layout: &Layout) -> Result<Object, TargetError> {
        let mut obj = Object::new();
        let text = obj.add_section(".text", SectionKind::Text, layout.code_align);
        for op in ssa.block_ops(body) {
            if let Some(f) = ssa.get::<FuncOp>(op) {
                func(dialects, ctx, ssa, &f, &mut obj, text, layout)?;
            } else if let Some(g) = self.data.global(ssa, op, layout) {
                global(g?, &mut obj, layout);
            } else {
                return Err(TargetError::new(format!("目标文件：不认识模块里的 op {}", ssa.op(op).name())));
            }
        }
        Ok(obj)
    }
}

fn func(dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, f: &FuncOp, obj: &mut Object, text: crate::SectionId, layout: &Layout) -> Result<(), TargetError> {
    let binding = if f.sym_visibility.as_deref() == Some("private") { Binding::Local } else { Binding::Global };
    if ssa.blocks(f.body).is_empty() {
        obj.symbol(&f.sym_name);
        return Ok(());
    }
    let (bytes, fixups) = print_mc(dialects, ctx, ssa, f.body).map_err(|e| TargetError::new(format!("@{}：{e}", f.sym_name)))?.into_parts();
    let base = obj.append(text, &bytes, layout.code_align, layout.code_fill);
    obj.define(&f.sym_name, text, base, bytes.len() as u64, binding, SymbolKind::Func);
    for x in fixups {
        let Target::Symbol(name) = &x.target else {
            return Err(TargetError::new(format!("@{}：跳转到块的 fixup 没有回填", f.sym_name)));
        };
        let op = x.op.ok_or_else(|| TargetError::new("fixup 不知道是哪个 op 登记的"))?;
        let ns = ssa.op(op).dialect();
        let fixup = dialects
            .fixups(ns)
            .and_then(|fx| fx.name(x.kind))
            .ok_or_else(|| TargetError::new(format!("方言 {ns} 没有给 fixup 种类 {} 起名字", x.kind.0)))?;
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
    Ok(())
}

fn global(g: Global, obj: &mut Object, layout: &Layout) {
    let (kind, default_name) = match (&g.init, g.read_only) {
        (Init::External, _) => {
            obj.symbol(&g.name);
            return;
        }
        (_, true) => (SectionKind::ReadOnly, ".rodata"),
        (Init::Zero(_), false) => (SectionKind::Bss, ".bss"),
        (Init::Bytes { .. }, false) => (SectionKind::Data, ".data"),
    };
    let name = g.section.as_deref().unwrap_or(default_name);
    let s = obj.section(name).unwrap_or_else(|| obj.add_section(name, kind, 1));
    let (at, size) = match g.init {
        Init::Zero(size) if kind == SectionKind::Bss => (obj.reserve(s, size, g.align), size),
        Init::Zero(size) => (obj.append(s, &alloc::vec![0; size as usize], g.align, 0), size),
        Init::Bytes { bytes, relocs } => {
            let at = obj.append(s, &bytes, g.align, 0);
            let fixup = if layout.ptr_bytes == 8 { "abs64" } else { "abs32" };
            for r in relocs {
                let target = RelocTarget::Symbol(obj.symbol(&r.symbol));
                obj.add_reloc(
                    s,
                    Reloc {
                        insn: at + r.offset,
                        len: u32::from(layout.ptr_bytes),
                        at: 0,
                        fixup,
                        target,
                        addend: r.addend,
                    },
                );
            }
            (at, bytes.len() as u64)
        }
        Init::External => unreachable!("上面已返回"),
    };
    obj.define(&g.name, s, at, size, g.binding, SymbolKind::Object);
}

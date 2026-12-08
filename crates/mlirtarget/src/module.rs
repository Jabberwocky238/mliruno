//! 把一个模块编码成 [`Object`]：
//! - 每个有函数体的 `func.func` 是一个任务（SPEC 8.1 按函数切），用 `print_mc` 编码；执行器并行跑，结果按函数顺序
//!   放进 `.text`（[`ObjectBuilder::build`] 放进内存，流式写出时直接写进文件）。函数成为函数符号；只有声明的成为
//!   未定义符号；`sym_visibility = "private"` 的是局部符号。指向符号的 fixup 成为重定位。
//! - 定义全局数据的 op（行为 [`GlobalData`](crate::GlobalData)，查构建器保存的 [`DataTable`]）进 `.data` / `.rodata` / `.bss`
//!   或指定的节，成为对象符号；数据里的地址成为 `abs64` / `abs32` 重定位。
//! - 其他 op 报错。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context};
use mlirformat::dialects::func::FuncOp;
use mlirformat::dialects::llvm::{AddressOfOp, AliasOp, GlobalOp};
use mlirformat::{Dialects, Linkage, SsaCfg, Symbol, Target};
use moremath::Executor;

use crate::data::{DataTable, Global, Init};
use crate::object::{Binding, Layout, Object, Reloc, RelocTarget, SectionId, SectionKind, SymbolKind};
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

/// 一个函数编码的结果（在任务里算出，交回调用线程放置）
struct Encoded {
    name: String,
    linkage: Linkage,
    bytes: Vec<u8>,
    /// （指令偏移，指令长度，字段偏移，fixup 名字，目标，addend）
    relocs: Vec<(u64, u32, u32, &'static str, Dest, i64)>,
}

/// 重定位目标（放进节之前）：符号名，或本函数内的字节偏移（如 RISC-V `%pcrel_lo` 指向配对的 `auipc`）
enum Dest {
    Symbol(String),
    Here(u64),
}

/// 模块的输入：方言、上下文、IR 与模块体
#[derive(Clone, Copy)]
pub(crate) struct Input<'i, 'a> {
    pub(crate) dialects: &'i Dialects,
    pub(crate) ctx: &'i Context,
    pub(crate) ssa: &'i SsaCfg<'a>,
    pub(crate) body: BlockId,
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

    /// 把块 `body`（模块的函数体，或 `ssa.top()`）里的函数与全局数据编码成目标文件；函数由 `exec` 并行编码
    pub fn build<X: Executor>(&self, exec: &X, dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, body: BlockId, layout: &Layout) -> Result<Object, TargetError> {
        let mut obj = Object::new();
        let text = obj.add_section(".text", SectionKind::Text, layout.code_align);
        let input = Input { dialects, ctx, ssa, body };
        self.fill(exec, input, layout, &mut obj, text, |obj, bytes| Ok(obj.append(text, bytes, layout.code_align, layout.code_fill)))?;
        Ok(obj)
    }

    /// 同 [`ObjectBuilder::build`]，但 `.text` 是流式写出的节：内容不进内存，每个函数编码好就交给 `place`
    /// （参数：对齐填充的字节数、函数的字节），由它写进文件里 `text_offset` 起的位置
    pub(crate) fn stream<X: Executor>(
        &self,
        exec: &X,
        input: Input<'_, '_>,
        layout: &Layout,
        text_offset: u64,
        mut place: impl FnMut(u64, &[u8]) -> Result<(), TargetError>,
    ) -> Result<Object, TargetError> {
        let mut obj = Object::new();
        let text = obj.add_streamed_section(".text", SectionKind::Text, layout.code_align, text_offset);
        self.fill(exec, input, layout, &mut obj, text, |obj, bytes| {
            let before = obj.section_len(text);
            let at = obj.advance(text, bytes.len() as u64, layout.code_align);
            place(at - before, bytes)?;
            Ok(at)
        })?;
        Ok(obj)
    }

    /// 全局数据先按顺序放好；函数交给 `exec` 并行编码，按顺序经 `place`（返回函数在 `.text` 里的偏移）放进 `text`
    fn fill<X: Executor>(
        &self,
        exec: &X,
        input: Input<'_, '_>,
        layout: &Layout,
        obj: &mut Object,
        text: SectionId,
        mut place: impl FnMut(&mut Object, &[u8]) -> Result<u64, TargetError>,
    ) -> Result<(), TargetError> {
        let Input { ssa, body, .. } = input;
        let mut funcs = Vec::new();
        // 别名：（名字，指向的符号，绑定），都放好之后再定义
        let mut aliases = Vec::new();
        // 模块里的 op；嵌套的 `builtin.module` 展开，模块级的元数据（`llvm.module_flags` 等）不出东西
        let mut ops = Vec::new();
        let mut stack = alloc::vec![body];
        while let Some(b) = stack.pop() {
            for op in ssa.block(b).ops() {
                match &**ssa.op(op).data().name() {
                    "builtin.module" => stack.extend(ssa.op(op).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().copied())),
                    "llvm.module_flags" | "llvm.mlir.ident" | "llvm.linker_options" => {}
                    // `llvm.metadata` 节里的全局（`llvm.used`、`llvm.compiler.used`）只给 LLVM 自己看，不出东西
                    "llvm.mlir.global" if ssa.op(op).get::<GlobalOp>().is_some_and(|g| matches!(&g.section, Some(mlircontext::Attribute::Str { lit, .. }) if &**lit == "llvm.metadata")) => {}
                    _ => ops.push(op),
                }
            }
        }
        for op in ops {
            if let Some(f) = ssa.op(op).get::<FuncOp>() {
                if ssa.region(f.body).blocks().is_empty() {
                    obj.symbol(&f.sym_name);
                } else {
                    funcs.push(f);
                }
            } else if let Some(g) = self.data.global(ssa, op, layout) {
                global(g?, obj, layout);
            } else if let Some(a) = ssa.op(op).get::<AliasOp>() {
                aliases.push((String::from(a.name()), alias_target(ssa, &a).ok_or_else(|| TargetError::new(format!("llvm.mlir.alias @{}：初值不是一个符号的地址", a.name())))?, Binding::of(a.linkage())));
            } else {
                return Err(TargetError::new(format!("目标文件：不认识模块里的 op {}", ssa.op(op).data().name())));
            }
        }
        let tasks: Vec<_> = funcs.iter().map(|f| move || encode(input, f)).collect();
        let mut first_err = None;
        exec.execute_ordered(tasks, |r| {
            if first_err.is_some() {
                return;
            }
            if let Err(e) = r.and_then(|e| put(obj, text, e, layout, &mut place)) {
                first_err = Some(e);
            }
        });
        if let Some(e) = first_err {
            return Err(e);
        }
        for (name, target, binding) in aliases {
            if !obj.alias(&name, &target, binding) {
                return Err(TargetError::new(format!("llvm.mlir.alias @{name}：指向的 @{target} 不在本模块里")));
            }
        }
        Ok(())
    }
}

/// 别名指向的符号：initializer 里返回的 `llvm.mlir.addressof`
fn alias_target(ssa: &SsaCfg<'_>, a: &AliasOp) -> Option<String> {
    let &entry = ssa.region(a.initializer).blocks().first()?;
    ssa.block(entry).ops().find_map(|o| {
        let x = ssa.op(o).get::<AddressOfOp>()?;
        let mlircontext::Attribute::SymbolRef(path) = &x.global_name else { return None };
        let s = path.last()?;
        Some(String::from(s.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(s)))
    })
}

/// 编码一个函数（在任务里跑）
fn encode(input: Input<'_, '_>, f: &FuncOp) -> Result<Encoded, TargetError> {
    let Input { dialects, ctx, ssa, .. } = input;
    let (bytes, fixups) = dialects.print_mc(ctx, ssa, f.body).map_err(|e| TargetError::new(format!("@{}：{e}", f.sym_name)))?.into_parts();
    let mut relocs = Vec::with_capacity(fixups.len());
    for x in fixups {
        let dest = match &x.target {
            Target::Symbol(name) => Dest::Symbol(String::from(&**name)),
            Target::Here(at) => Dest::Here(*at as u64),
            _ => return Err(TargetError::new(format!("@{}：跳转到块的 fixup 没有回填", f.sym_name))),
        };
        let op = x.op.ok_or_else(|| TargetError::new("fixup 不知道是哪个 op 登记的"))?;
        let ns = ssa.op(op).data().dialect();
        let fixup = dialects
            .fixups(ns)
            .and_then(|fx| fx.name(x.kind))
            .ok_or_else(|| TargetError::new(format!("方言 {ns} 没有给 fixup 种类 {} 起名字", x.kind.0)))?;
        relocs.push((x.insn as u64, x.len as u32, x.at as u32, fixup, dest, x.addend));
    }
    Ok(Encoded { name: String::from(&*f.sym_name), linkage: f.linkage(), bytes, relocs })
}

/// 把编码好的函数放进 `text`：定义函数符号、登记重定位。可合并的（linkonce / weak）单独放进 `.text.<名字>`，
/// 以函数名为签名成一个 COMDAT 节组
fn put(obj: &mut Object, text: SectionId, e: Encoded, layout: &Layout, place: &mut impl FnMut(&mut Object, &[u8]) -> Result<u64, TargetError>) -> Result<(), TargetError> {
    let (text, base) = if e.linkage.is_mergeable() {
        let s = obj.add_section(format!(".text.{}", e.name), SectionKind::Text, layout.code_align);
        obj.add_comdat(&e.name, alloc::vec![s]);
        (s, obj.append(s, &e.bytes, layout.code_align, layout.code_fill))
    } else {
        (text, place(obj, &e.bytes)?)
    };
    obj.define(&e.name, text, base, e.bytes.len() as u64, Binding::of(e.linkage), SymbolKind::Func);
    for (insn, len, at, fixup, target, addend) in e.relocs {
        let target = match target {
            Dest::Symbol(name) => RelocTarget::Symbol(obj.symbol(&name)),
            Dest::Here(at) => RelocTarget::Here(text, base + at),
        };
        obj.add_reloc(text, Reloc { insn: base + insn, len, at, fixup, target, addend });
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
    let s = if g.linkage.is_mergeable() {
        // 可合并的单独成节（`.data.<名字>` 等），以符号名为签名成一个 COMDAT 节组
        let s = obj.add_section(format!("{name}.{}", g.name), kind, 1);
        obj.add_comdat(&g.name, alloc::vec![s]);
        s
    } else {
        obj.section(name).unwrap_or_else(|| obj.add_section(name, kind, 1))
    };
    let (at, size) = match g.init {
        Init::Zero(size) if kind == SectionKind::Bss => (obj.reserve(s, size, g.align), size),
        Init::Zero(size) => (obj.append(s, &alloc::vec![0; size as usize], g.align, 0), size),
        Init::Bytes { bytes, relocs } => {
            let at = obj.append(s, &bytes, g.align, 0);
            let fixup = if layout.ptr_bytes == 8 { "abs64" } else { "abs32" };
            for r in relocs {
                let target = RelocTarget::Symbol(obj.symbol(&r.symbol));
                obj.add_reloc(s, Reloc { insn: at + r.offset, len: u32::from(layout.ptr_bytes), at: 0, fixup, target, addend: r.addend });
            }
            (at, bytes.len() as u64)
        }
        Init::External => unreachable!("上面已返回"),
    };
    obj.define(&g.name, s, at, size, Binding::of(g.linkage), SymbolKind::Object);
}

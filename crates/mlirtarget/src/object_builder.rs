//! 把一个模块编码成 [`Object`]：
//! - 每个有函数体的 `func.func` 是一个任务（SPEC 8.1 按函数切），用 `print_mc` 编码；执行器并行跑，结果按函数顺序
//!   放进 `.text`（[`ObjectBuilder::build`] 放进内存，流式写出时直接写进文件）。函数成为函数符号；只有声明的成为
//!   未定义符号；`sym_visibility = "private"` 的是局部符号。指向符号的 fixup 成为重定位。
//! - 定义全局数据的 op（行为 [`GlobalData`](crate::GlobalData)，查构建器保存的 [`DataTable`]）进 `.data` / `.rodata` / `.data.rel.ro` / `.bss`
//!   或指定的节，成为对象符号；数据里的地址成为 `abs64` / `abs32` 重定位。
//! - 其他 op 报错。

use functable::Executor;
use mlircontext::{AttrData, BlockId, OpId, OpRef, StaticSingleAssignment};
use mlirformat::FixupKind;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(feature = "dialect-aarch64")]
use mlirformat::dialects::aarch64;
#[cfg(feature = "dialect-riscv")]
use mlirformat::dialects::riscv;
#[cfg(feature = "dialect-x86")]
use mlirformat::dialects::x86;
use mlirformat::dialects::func::FuncOp;
use mlirformat::dialects::llvm::{AddressOfOp, AliasOp, GlobalOp};
use mlirformat::{Linkage, Symbol, Target as FixupTarget};

use crate::data::{DataTable, Global, Init, symbol_of};
use crate::object::{Binding, Layout, Object, Reloc, RelocTarget, SectionId, SectionKind, SymbolKind};
use crate::unwind::{self, CallSite, Frame, Lsda, Row, Rule};
use crate::{Module, TargetError};

/// 模块 → [`Object`] 的构建器；保存"全局数据"的注册表，外部可再登记自己方言的 op
pub struct ObjectBuilder {
    data: DataTable,
    /// 每个函数、每个全局量各自成节（`.text.<名字>`、`.rodata.<名字>` ……，同 `-ffunction-sections -fdata-sections`），
    /// 链接时 `--gc-sections` 才能按符号删掉没用到的
    own_sections: bool,
    /// 位置无关：带重定位的只读数据放 `.data.rel.ro`（见 [`ObjectBuilder::position_independent`]）
    pic: bool,
}

impl Default for ObjectBuilder {
    /// 登记了上游方言全部实现
    fn default() -> Self {
        Self { data: DataTable::upstream(), own_sections: false, pic: false }
    }
}

/// 一个函数编码的结果（在任务里算出，交回调用线程放置）
struct Encoded {
    name: String,
    linkage: Linkage,
    bytes: Vec<u8>,
    /// （指令偏移，指令长度，字段偏移，fixup 名字，目标，addend）
    relocs: Vec<(u64, u32, u32, FixupKind, Dest, i64)>,
    /// 调用帧信息（寄存器分配放上的 `aarch64.cfi` 等）；没有时不出 FDE
    cfi: Vec<Row>,
    /// 有落地块时的异常处理表
    lsda: Option<Lsda>,
}

/// 重定位目标（放进节之前）：符号名，或本函数内的字节偏移（如 RISC-V `%pcrel_lo` 指向配对的 `auipc`）
enum Dest {
    Symbol(String),
    Here(u64),
}

impl ObjectBuilder {
    /// 同 [`Default`]
    pub fn new() -> Self {
        Self::default()
    }

    /// 每个函数、每个全局量各自成节（见字段说明）；缺省不分
    pub fn function_sections(mut self, on: bool) -> Self {
        self.own_sections = on;
        self
    }

    /// 目标文件要链接成位置无关的（PIE、共享库）：只读数据里有地址的（虚表、指针表）放 `.data.rel.ro`，没有地址的仍在
    /// `.rodata`（同 LLVM 的 `getKindForGlobal`：重定位模式不是 static 时）。地址要装载时才填，放在 `.rodata` 里链接器会报
    /// `recompile with -fPIC` 或留下 TEXTREL。缺省关：静态链接、裸机的链接脚本往往只认 `.rodata`
    pub fn position_independent(mut self, on: bool) -> Self {
        self.pic = on;
        self
    }

    /// 函数起点的对齐：目标的与环头对齐取大
    fn code_layout(&self, layout: &Layout) -> Layout {
        Layout { code_align: layout.code_align.max(layout.loop_align), ..*layout }
    }

    /// "全局数据"的注册表
    pub fn data_mut(&mut self) -> &mut DataTable {
        &mut self.data
    }

    /// 把模块里的函数与全局数据编码成目标文件；函数由 `exec` 并行编码
    pub fn build(&self, exec: &impl Executor, input: Module<'_, '_>, layout: &Layout) -> Result<Object, TargetError> {
        let layout = &self.code_layout(layout);
        let mut obj = Object::new();
        let text = obj.add_section(".text", SectionKind::Text, layout.code_align);
        let own = self.own_sections;
        self.fill(exec, input, layout, &mut obj, |obj, name, bytes| {
            let s = if own { obj.add_section(format!(".text.{name}"), SectionKind::Text, layout.code_align) } else { text };
            Ok((s, obj.append(s, bytes, layout.code_align, layout.code_fill)))
        })?;
        Ok(obj)
    }

    /// 同 [`ObjectBuilder::build`]，但代码节是流式写出的：内容不进内存，每个函数编码好就交给 `place`
    /// （参数：对齐填充的字节数、函数的字节），由它依次写进文件里 `text_offset` 起的位置。
    /// 各自成节时每个函数的 `.text.<名字>` 在文件里一个接一个
    pub(crate) fn stream(
        &self,
        exec: &impl Executor,
        input: Module<'_, '_>,
        layout: &Layout,
        text_offset: u64,
        mut place: impl FnMut(u64, &[u8]) -> Result<(), TargetError>,
    ) -> Result<Object, TargetError> {
        let layout = &self.code_layout(layout);
        let mut obj = Object::new();
        let text = obj.add_streamed_section(".text", SectionKind::Text, layout.code_align, text_offset);
        let own = self.own_sections;
        // 文件里写到哪了（各自成节时用）
        let mut pos = text_offset;
        self.fill(exec, input, layout, &mut obj, |obj, name, bytes| {
            if own {
                let start = pos.next_multiple_of(layout.code_align.max(1));
                let s = obj.add_streamed_section(format!(".text.{name}"), SectionKind::Text, layout.code_align, start);
                let at = obj.advance(s, bytes.len() as u64, layout.code_align);
                place(start - pos, bytes)?;
                pos = start + bytes.len() as u64;
                return Ok((s, at));
            }
            let before = obj.section_len(text);
            let at = obj.advance(text, bytes.len() as u64, layout.code_align);
            place(at - before, bytes)?;
            Ok((text, at))
        })?;
        Ok(obj)
    }

    /// 全局数据先按顺序放好；函数交给 `exec` 并行编码，按顺序经 `place`（参数：函数名、字节；返回放进的节与偏移）放好
    fn fill(
        &self,
        exec: &impl Executor,
        input: Module<'_, '_>,
        layout: &Layout,
        obj: &mut Object,
        mut place: impl FnMut(&mut Object, &str, &[u8]) -> Result<(SectionId, u64), TargetError>,
    ) -> Result<(), TargetError> {
        let ssa = input.ssa;
        let ctx = ssa.ctx();
        let mut funcs = Vec::new();
        // 别名：（名字，指向的符号，绑定），都放好之后再定义
        let mut aliases = Vec::new();
        // 模块里的 op（嵌套的 `builtin.module` 已展开）；模块级的元数据（`llvm.module_flags` 等）不出东西
        let ops = input.ops().into_iter().filter(|&op| match ssa.op(op).name() {
            "llvm.module_flags" | "llvm.mlir.ident" | "llvm.linker_options" => false,
            // `llvm.metadata` 节里的全局（`llvm.used`、`llvm.compiler.used`）只给 LLVM 自己看，不出东西
            "llvm.mlir.global" => !ssa.op(op).get::<GlobalOp>().is_some_and(|g| g.section.is_some_and(|a| matches!(ctx.attr_data(a), AttrData::Str { text, .. } if ctx.sym_str(*text) == "llvm.metadata"))),
            _ => true,
        });
        for op in ops {
            if let Some(f) = ssa.op(op).get::<FuncOp>() {
                if ssa.region(f.body).blocks().is_empty() {
                    obj.symbol(&f.sym_name);
                } else {
                    funcs.push(f);
                }
            } else if let Some(g) = self.data.global(ssa, op, layout) {
                global(g?, obj, layout, self.own_sections, self.pic);
            } else if let Some(a) = ssa.op(op).get::<AliasOp>() {
                let name = a.name(ctx);
                let target = alias_target(ssa, &a).ok_or_else(|| TargetError::new(format!("llvm.mlir.alias @{name}：初值不是一个符号的地址")))?;
                aliases.push((String::from(name), target, Binding::of(a.linkage(ctx))));
            } else {
                return Err(TargetError::new(format!("目标文件：不认识模块里的 op {}", ssa.op(op).name())));
            }
        }
        let mut frames = Vec::new();
        // 一批编好、按次序放进去再编下一批：编好没放的只有一批
        for funcs in funcs.chunks(exec.threads() * BATCH) {
            let mut codes: Vec<_> = funcs.iter().map(|_| None).collect();
            exec.scope(|s| {
                for (f, code) in funcs.iter().zip(&mut codes) {
                    s.execute(move || *code = Some(encode(input, f, layout.loop_align as usize, layout.loop_max_pad as usize)), None);
                }
            });
            for code in codes.into_iter().flatten() {
                frames.extend(put(obj, code?, layout, &mut place)?);
            }
        }
        if let Some(cf) = &layout.unwind {
            unwind::eh_frame(obj, layout, cf, &frames);
        }
        for (name, target, binding) in aliases {
            if !obj.alias(&name, target, binding) {
                return Err(TargetError::new(format!("llvm.mlir.alias @{name}：指向的 @{target} 不在本模块里")));
            }
        }
        Ok(())
    }
}

/// 别名指向的符号：initializer 里返回的 `llvm.mlir.addressof`
fn alias_target<'s>(ssa: &'s StaticSingleAssignment<'_>, a: &AliasOp) -> Option<&'s str> {
    let &entry = ssa.region(a.initializer).blocks().first()?;
    ssa.block(entry).ops().find_map(|o| symbol_of(ssa.ctx(), &ssa.op(o).get::<AddressOfOp>()?))
}

/// 一批编多少个函数：每个线程这么多
pub(crate) const BATCH: usize = 32;

/// 编码一个函数（在任务里跑）
fn encode(input: Module<'_, '_>, f: &FuncOp, loop_align: usize, loop_max_pad: usize) -> Result<Encoded, TargetError> {
    let Module { dialects, ctx, ssa, .. } = input;
    let out = dialects.print_mc(ctx, ssa, f.body, loop_align, loop_max_pad).map_err(|e| TargetError::new(format!("@{}：{e}", f.sym_name)))?;
    let cfi = cfi_rows(ssa, out.op_offsets());
    let lsda = lsda(ssa, out.op_offsets(), out.as_bytes().len() as u64);
    let (bytes, fixups) = out.into_parts();
    let mut relocs = Vec::with_capacity(fixups.len());
    for x in fixups {
        let dest = match &x.target {
            FixupTarget::Symbol(name) => Dest::Symbol(String::from(&**name)),
            FixupTarget::Here(at) => Dest::Here(*at as u64),
            _ => return Err(TargetError::new(format!("@{}：跳转到块的 fixup 没有回填", f.sym_name))),
        };
        relocs.push((x.insn as u64, x.len as u32, x.at as u32, x.kind, dest, x.addend));
    }
    Ok(Encoded { name: String::from(&*f.sym_name), linkage: f.linkage(ssa.ctx()), bytes, relocs, cfi, lsda })
}

/// 函数的异常处理表（有 `aarch64.invoke` / `x86.invoke` 时）：每个调用（`bl` / `blr` / `call` / `invoke`）一个调用点，invoke 的落地点是
/// 它的 `unwind` 块的开头（`starts` 为各 op 的偏移，`len` 为函数的字节数）
fn lsda(ssa: &StaticSingleAssignment<'_>, starts: &[(OpId, usize)], len: u64) -> Option<Lsda> {
    let at: alloc::collections::BTreeMap<OpId, u64> = starts.iter().map(|&(o, k)| (o, k as u64)).collect();
    let mut personality = None;
    let mut sites = Vec::new();
    let mut any = false;
    for (k, &(op, start)) in starts.iter().enumerate() {
        let o = ssa.op(op);
        let end = starts[k + 1..].iter().map(|&(_, e)| e as u64).find(|&e| e > start as u64).unwrap_or(len);
        // 各目标的 invoke：落地块，与那里的落地标记（personality、是否捕获一切）
        let landing = if let Some(u) = unwind_block(&o) {
            any = true;
            let marker = |b: BlockId| {
                ssa.block(b).ops().find_map(|x| landing_pad(ssa, x))
            };
            // 展开边拆出的中间块（分配器在里面把 x0 / x1 搬进落地块的块参数）没有标记：沿它唯一的后继找到落地块的标记
            let mut b = u;
            let mut pad = marker(b);
            for _ in 0..4 {
                if pad.is_some() {
                    break;
                }
                let Some(t) = ssa.block(b).last_op() else { break };
                let &[s] = ssa.op(t).successors() else { break };
                b = s;
                pad = marker(b);
            }
            let first = ssa.block(u).first_op().and_then(|x| at.get(&x).copied());
            if let Some((p, _)) = &pad {
                personality.get_or_insert_with(|| p.clone());
            }
            Some((first?, pad.is_some_and(|p| p.1)))
        } else if is_call(&o) {
            None
        } else {
            continue;
        };
        sites.push(CallSite { start: start as u64, len: end - start as u64, landing: landing.map(|l| l.0), catch_all: landing.is_some_and(|l| l.1) });
    }
    Some(Lsda { personality: personality.filter(|_| any)?, sites })
}

/// 各目标的 `invoke` 展开时去的落地块；不是 `invoke` 为 `None`
fn unwind_block(o: &OpRef<&StaticSingleAssignment<'_>>) -> Option<BlockId> {
    #[cfg(feature = "dialect-aarch64")]
    if let Some(i) = o.get::<aarch64::Invoke>() {
        return Some(i.unwind);
    }
    #[cfg(feature = "dialect-x86")]
    if let Some(i) = o.get::<x86::Invoke>() {
        return Some(i.unwind);
    }
    #[cfg(feature = "dialect-riscv")]
    if let Some(i) = o.get::<riscv::Invoke>() {
        return Some(i.unwind);
    }
    None
}

/// 各目标的落地标记：（personality，是否捕获一切）
fn landing_pad(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<(String, bool)> {
    let o = ssa.op(o);
    #[cfg(feature = "dialect-aarch64")]
    if let Some(p) = o.get::<aarch64::LandingPad>() {
        return Some((p.personality.name, p.catch_all));
    }
    #[cfg(feature = "dialect-x86")]
    if let Some(p) = o.get::<x86::LandingPad>() {
        let AttrData::SymbolRef(s) = ssa.ctx().attr_data(p.personality) else { return None };
        return Some((String::from(ssa.ctx().sym_str(*s.last()?)), p.catch_all));
    }
    #[cfg(feature = "dialect-riscv")]
    if let Some(p) = o.get::<riscv::LandingPad>() {
        return Some((p.personality.name, p.catch_all));
    }
    None
}

/// 各目标的调用指令（不含 `invoke`）
fn is_call(o: &OpRef<&StaticSingleAssignment<'_>>) -> bool {
    #[cfg(feature = "dialect-aarch64")]
    if o.is::<aarch64::Bl>() || o.is::<aarch64::Blr>() {
        return true;
    }
    #[cfg(feature = "dialect-x86")]
    if o.is::<x86::Call>() || o.is::<x86::CallR64>() {
        return true;
    }
    #[cfg(feature = "dialect-riscv")]
    if o.is::<riscv::Call>() || o.is::<riscv::Jalr>() {
        return true;
    }
    false
}

/// 各目标的调用帧信息伪 op 换成的规则
fn cfi_rule(o: &OpRef<&StaticSingleAssignment<'_>>) -> Option<Rule> {
    #[cfg(feature = "dialect-aarch64")]
    if let Some(c) = o.get::<aarch64::Cfi>() {
        return Some(match c.kind {
            aarch64::Cfi::DEF_CFA_OFFSET => Rule::CfaOffset(c.offset),
            aarch64::Cfi::DEF_CFA => Rule::Cfa(c.reg, c.offset),
            _ => Rule::Offset(c.reg, c.offset),
        });
    }
    #[cfg(feature = "dialect-x86")]
    if let Some(c) = o.get::<x86::Cfi>() {
        return Some(match c.kind {
            x86::Cfi::DEF_CFA_OFFSET => Rule::CfaOffset(c.offset),
            x86::Cfi::DEF_CFA => Rule::Cfa(c.reg, c.offset),
            _ => Rule::Offset(c.reg, c.offset),
        });
    }
    #[cfg(feature = "dialect-riscv")]
    if let Some(c) = o.get::<riscv::Cfi>() {
        return Some(match c.kind {
            riscv::Cfi::DEF_CFA_OFFSET => Rule::CfaOffset(c.offset),
            riscv::Cfi::DEF_CFA => Rule::Cfa(c.reg, c.offset),
            _ => Rule::Offset(c.reg, c.offset),
        });
    }
    None
}

/// 函数里的调用帧信息伪 op（按编码次序，`starts` 为各 op 的偏移）换成 FDE 的行
fn cfi_rows(ssa: &StaticSingleAssignment<'_>, starts: &[(OpId, usize)]) -> Vec<Row> {
    starts
        .iter()
        .filter_map(|&(op, at)| {
            Some(Row { pc: at as u64, rule: cfi_rule(&ssa.op(op))? })
        })
        .collect()
}

/// 把编码好的函数放好（经 `place`）：定义函数符号、登记重定位。可合并的（linkonce / weak）单独放进 `.text.<名字>`，
/// 以函数名为签名成一个 COMDAT 节组。有调用帧信息时返回它的 FDE 来源
fn put(obj: &mut Object, e: Encoded, layout: &Layout, place: &mut impl FnMut(&mut Object, &str, &[u8]) -> Result<(SectionId, u64), TargetError>) -> Result<Option<Frame>, TargetError> {
    let (text, base) = if e.linkage.is_mergeable() {
        let s = obj.add_section(format!(".text.{}", e.name), SectionKind::Text, layout.code_align);
        obj.add_comdat(&e.name, alloc::vec![s]);
        (s, obj.append(s, &e.bytes, layout.code_align, layout.code_fill))
    } else {
        place(obj, &e.name, &e.bytes)?
    };
    let symbol = obj.define(&e.name, text, base, e.bytes.len() as u64, Binding::of(e.linkage), SymbolKind::Func);
    for (insn, len, at, fixup, target, addend) in e.relocs {
        let target = match target {
            Dest::Symbol(name) => RelocTarget::Symbol(obj.symbol(&name)),
            Dest::Here(at) => RelocTarget::Here(text, base + at),
        };
        obj.add_reloc(text, Reloc { insn: base + insn, len, at, fixup, target, addend });
    }
    Ok((!e.cfi.is_empty()).then(|| Frame { symbol, size: e.bytes.len() as u64, rows: e.cfi, lsda: e.lsda }))
}

fn global(g: Global, obj: &mut Object, layout: &Layout, own: bool, pic: bool) {
    let (kind, default_name) = match (&g.init, g.read_only) {
        (Init::External, _) => {
            let id = obj.symbol(&g.name);
            if g.thread_local {
                obj.mark_tls(id);
            }
            return;
        }
        (Init::Zero(_), _) if g.thread_local => (SectionKind::Tbss, ".tbss"),
        (Init::Bytes { .. }, _) if g.thread_local => (SectionKind::Tdata, ".tdata"),
        // 相对偏移（`pcrel32`）链接时就算定，不用装入时再改，留在 .rodata
        (Init::Bytes { relocs, .. }, true) if pic && relocs.iter().any(|r| !r.pcrel32) => (SectionKind::RelRo, ".data.rel.ro"),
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
    } else if own && g.section.is_none() {
        // 各自成节：`.rodata.<名字>`、`.data.<名字>`、`.bss.<名字>` ……（指定了节名的仍放进那一节）
        obj.add_section(format!("{name}.{}", g.name), kind, 1)
    } else {
        obj.section(name).unwrap_or_else(|| obj.add_section(name, kind, 1))
    };
    let (at, size) = match g.init {
        Init::Zero(size) if matches!(kind, SectionKind::Bss | SectionKind::Tbss) => (obj.reserve(s, size, g.align), size),
        Init::Zero(size) => (obj.append(s, &alloc::vec![0; size as usize], g.align, 0), size),
        Init::Bytes { bytes, relocs } => {
            // 只读常量数组按缓存行对齐，64–512 字节的对齐到不小于它的 2 的幂（这样
            // 一定不跨 4K 页；xxh3 的 192 字节 secret 跨页时每个 stripe 有一次跨页读，慢 1.9 倍），更大的只到 64
            let align = if matches!(kind, SectionKind::ReadOnly | SectionKind::RelRo) && bytes.len() >= 64 {
                let n = bytes.len() as u64;
                g.align.max(if n <= 512 { n.next_power_of_two() } else { 64 })
            } else {
                g.align
            };
            let at = obj.append(s, &bytes, align, 0);
            let fixup = if layout.ptr_bytes == 8 { FixupKind::ABS64 } else { FixupKind::ABS32 };
            for r in relocs {
                let target = RelocTarget::Symbol(obj.symbol(&r.symbol));
                let (len, fixup) = if r.pcrel32 { (4, FixupKind::PREL32) } else { (u32::from(layout.ptr_bytes), fixup) };
                obj.add_reloc(s, Reloc { insn: at + r.offset, len, at: 0, fixup, target, addend: r.addend });
            }
            (at, bytes.len() as u64)
        }
        Init::External => unreachable!("上面已返回"),
    };
    let sym_kind = if g.thread_local { SymbolKind::Tls } else { SymbolKind::Object };
    obj.define(&g.name, s, at, size, Binding::of(g.linkage), sym_kind);
}

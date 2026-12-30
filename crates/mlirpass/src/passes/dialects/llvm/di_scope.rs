//! `DiScopeForLlvmFunc`：给模块里的 `llvm.func` 补调试信息作用域（MLIR 的 `-ensure-debug-info-scope-on-llvm-func`，
//! `DIScopeForLLVMFuncOp.cpp`）。
//!
//! - 编译单元：模块位置里融合着 `#llvm.di_compile_unit` 时用它，否则新建一个（文件取模块位置所在的文件，没有时为
//!   `<unknown>`；`distinct` 编号接在 IR 里已有的之后）。
//! - 每个还没有 `#llvm.di_subprogram` 的函数：位置改成 `fused<#llvm.di_subprogram<..>>[原位置]`。有函数体的是定义（独有
//!   `distinct` 编号、挂编译单元、`Definition|Optimized`），没有的是声明（`Optimized`）。文件与行取函数位置所在的文件位置，
//!   没有时行为 1、文件同编译单元。
//! - 函数里的 op：位置是 `callsite` 的，被调一侧逐层包进 `#llvm.di_lexical_block_file`；所在文件与函数不同的，包一层
//!   `#llvm.di_lexical_block_file`。
//!
//! 位置是 op 上 `loc(..)` 的文字（[`Location`]）；没写 `loc(..)` 的 op 当作 `unknown`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use functable::MultiThreadExecutor;
use mlircontext::{OpId, AttrData};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;
use mlirformat::Location;

use crate::{Pass, PassCx, PassError};

/// 补调试信息作用域
pub struct DiScopeForLlvmFunc {
    emission_kind: &'static str,
}

impl Default for DiScopeForLlvmFunc {
    fn default() -> Self {
        Self { emission_kind: "LineTablesOnly" }
    }
}

impl DiScopeForLlvmFunc {
    pub fn new() -> Self {
        Self::default()
    }

    /// 新建的编译单元的 `emissionKind`：`None`、`Full`、`LineTablesOnly`（缺省）、`DebugDirectivesOnly`
    pub fn emission_kind(mut self, kind: &'static str) -> Self {
        self.emission_kind = kind;
        self
    }
}

/// `#llvm.di_file<"文件名" in "目录">`（同 `llvm::sys::path::filename` / `parent_path`）
fn di_file(path: &str) -> String {
    let (dir, name) = match path.rfind('/') {
        Some(0) => ("/", &path[1..]),
        Some(i) => (&path[..i], &path[i + 1..]),
        None => ("", path),
    };
    format!("#llvm.di_file<{} in {}>", quoted(name), quoted(dir))
}

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

const UNKNOWN_FILE: &str = "#llvm.di_file<\"<unknown>\" in \"\">";

/// 元数据以 `#llvm.di_compile_unit<` 开头的融合位置里，编译单元的 `file = ..`
fn compile_unit_file(cu: &str) -> Option<&str> {
    let at = cu.find("file = ")? + "file = ".len();
    let rest = &cu[at..];
    // 到配对的 `>`（跳过字符串）
    let (b, mut depth, mut i) = (rest.as_bytes(), 0i32, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'<' => depth += 1,
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[..=i]);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn loc_of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Location {
    let ctx = ssa.ctx();
    ssa.op(op).data().loc().map_or(Location::Unknown, |l| Location::parse(ctx.sym_str(l)))
}

fn set_loc(ssa: &mut StaticSingleAssignment<'_>, op: OpId, loc: &Location) {
    let ctx = &ssa.ctx().clone();
    ssa.op_mut(op).edit(|o, _| o.set_loc(Some(ctx.sym(&loc.to_string()))));
}

/// IR 里已用到的 `distinct[N]` 编号的下一个
fn next_distinct(ssa: &StaticSingleAssignment<'_>, root: OpId) -> u64 {
    let ctx = ssa.ctx();
    let mut next = 0;
    for o in ssa.op(root).preorder() {
        let Some(l) = ssa.op(o).data().loc() else { continue };
        let mut rest: &str = ctx.sym_str(l);
        while let Some(i) = rest.find("distinct[") {
            rest = &rest[i + "distinct[".len()..];
            if let Some(n) = rest.split(']').next().and_then(|d| d.parse::<u64>().ok()) {
                next = next.max(n + 1);
            }
        }
    }
    next
}

/// 被调一侧的位置逐层包进词法块文件（MLIR `getNestedLoc`）
fn nested(scope: &str, callee: &Location) -> Location {
    let file = callee.file_loc().map_or_else(|| String::from(UNKNOWN_FILE), |(f, _)| di_file(f));
    let block = format!("#llvm.di_lexical_block_file<scope = {scope}, file = {file}, discriminator = 0>");
    let inner = match callee {
        Location::CallSite { callee: c, .. } => nested(&block, c),
        other => other.clone(),
    };
    Location::Fused { metadata: Some(block), locs: alloc::vec![inner] }
}

impl Pass for DiScopeForLlvmFunc {
    fn name(&self) -> &str {
        "ensure-debug-info-scope-on-llvm-func"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = _cx.ctx();
        let module_loc = loc_of(ssa, op);
        let mut distinct = next_distinct(ssa, op);
        let cu = match module_loc.fused_with("#llvm.di_compile_unit<") {
            Some(cu) => String::from(cu),
            None => {
                let file = module_loc.file_loc().map_or_else(|| String::from(UNKNOWN_FILE), |(f, _)| di_file(f));
                let id = distinct;
                distinct += 1;
                format!("#llvm.di_compile_unit<id = distinct[{id}]<>, sourceLanguage = DW_LANG_C, file = {file}, producer = \"MLIR\", isOptimized = true, emissionKind = {}>", self.emission_kind)
            }
        };
        let cu_file = String::from(compile_unit_file(&cu).unwrap_or(UNKNOWN_FILE));
        let ops: alloc::vec::Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        for o in ops {
            if let Some(f) = ssa.op(o).get::<llvm::LLVMFuncOp>() {
                let loc = loc_of(ssa, o);
                if loc.fused_with("#llvm.di_subprogram<").is_some() {
                    continue;
                }
                let (file, line) = match loc.file_loc() {
                    Some((path, line)) => (di_file(path), line),
                    None => (cu_file.clone(), 1),
                };
                let name = match ctx.attr_data(f.sym_name) {
                    AttrData::Str { text, .. } => ctx.sym_str(*text),
                    _ => "",
                };
                let external = ssa.region(f.body).blocks().is_empty();
                let head = if external {
                    String::new()
                } else {
                    let id = distinct;
                    distinct += 1;
                    format!("id = distinct[{id}]<>, compileUnit = {cu}, ")
                };
                let flags = if external { "Optimized" } else { "\"Definition|Optimized\"" };
                let sp = format!(
                    "#llvm.di_subprogram<{head}scope = {file}, name = {n}, linkageName = {n}, file = {file}, line = {line}, scopeLine = {line}, subprogramFlags = {flags}, type = #llvm.di_subroutine_type<callingConvention = DW_CC_normal>>",
                    n = quoted(&name)
                );
                set_loc(ssa, o, &Location::Fused { metadata: Some(sp), locs: alloc::vec![loc] });
                continue;
            }
            let Some(func) = ssa.op(o).ancestors().find(|a| ssa.op(*a).is::<llvm::LLVMFuncOp>()) else { continue };
            let func_loc = loc_of(ssa, func);
            let scope = match &func_loc {
                Location::Fused { metadata: Some(m), .. } if m.starts_with("#llvm.di_subprogram<") => Some(m.clone()),
                _ => None,
            };
            let loc = loc_of(ssa, o);
            if let Location::CallSite { callee, caller } = &loc {
                if let Some(scope) = scope {
                    set_loc(ssa, o, &Location::CallSite { callee: Box::new(nested(&scope, callee)), caller: caller.clone() });
                }
                continue;
            }
            let (Some((op_file, _)), Some((func_file, _))) = (loc.file_loc(), func_loc.file_loc()) else { continue };
            if op_file == func_file {
                continue;
            }
            let Some(scope) = scope else { continue };
            let block = format!("#llvm.di_lexical_block_file<scope = {scope}, file = {}, discriminator = 0>", di_file(op_file));
            set_loc(ssa, o, &Location::Fused { metadata: Some(block), locs: alloc::vec![loc] });
        }
        Ok(())
    }
}

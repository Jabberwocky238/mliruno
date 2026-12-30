//! `AddComdats`：给 `linkonce` / `linkonce_odr` 的 `llvm.func` 加上 comdat（MLIR 的 `-llvm-add-comdats`，
//! `AddComdats.cpp`）。
//!
//! 模块里没有名为 `__llvm_comdat` 的 `llvm.comdat` 时在模块开头建一个；每个这样的函数在它里面开头插一个同名的
//! `llvm.comdat_selector @函数 any`（所以后处理的排在前面，同上游），函数的 `comdat` 设为 `@__llvm_comdat::@函数`。

use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, OpId, Context};
use mlirformat::dialects::llvm::{self, Comdat};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 放 comdat 选择器的 `llvm.comdat` 的名字（同上游）
const COMDAT: &str = "__llvm_comdat";

/// llvm-add-comdats
pub struct AddComdats {
    behaviors: Behaviors,
}

impl Default for AddComdats {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl AddComdats {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 符号属性的名字（`@f` / `"f"`）
fn symbol_name(ctx: &Context, a: Attr) -> Option<String> {
    match ctx.attr_data(a) {
        AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
        AttrData::SymbolRef(p) => p.first().map(|s| String::from(ctx.sym_str(*s).trim_start_matches('@'))),
        _ => None,
    }
}

impl<E: Executor + Sync> Pass<E> for AddComdats {
    fn name(&self) -> &str {
        "llvm-add-comdats"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let Some(&r) = ssa.op(op).regions().first() else { return Ok(()) };
        let Some(&top) = ssa.region(r).blocks().first() else { return Ok(()) };
        let funcs: Vec<OpId> = ssa
            .block(top)
            .ops()
            .filter(|&o| {
                ssa.op(o).get::<llvm::LLVMFuncOp>().is_some_and(|f| matches!(f.linkage, Some(mlirformat::Linkage::Linkonce | mlirformat::Linkage::LinkonceOdr)))
            })
            .collect();
        if funcs.is_empty() {
            return Ok(());
        }
        let existing = ssa.block(top).ops().find(|&o| ssa.op(o).get::<llvm::ComdatOp>().is_some_and(|c| symbol_name(ctx, c.sym_name.0).as_deref() == Some(COMDAT)));
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let body = match existing {
            Some(c) => {
                let region = rw.ssa().op(c).regions()[0];
                match rw.ssa().region(region).blocks().first() {
                    Some(&b) => b,
                    None => rw.add_block(region),
                }
            }
            None => {
                let c = rw.create_at(&llvm::ComdatOp { sym_name: mlirformat::SymbolName(ctx.str_attr(&COMDAT)), ..Default::default() }, At::Start(top));
                let region = rw.ssa().op(c).regions()[0];
                rw.add_block(region)
            }
        };
        for f in funcs {
            let Some(mut fo) = rw.ssa().op(f).get::<llvm::LLVMFuncOp>() else { continue };
            let Some(name) = symbol_name(ctx, fo.sym_name) else { continue };
            let sel = llvm::ComdatSelectorOp { sym_name: mlirformat::SymbolName(ctx.str_attr(&name)), comdat: Comdat::Any, ..Default::default() };
            rw.create_at(&sel, At::Start(body));
            fo.comdat = Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&COMDAT), ctx.sym(&name)]).into())));
            rw.update(f, &fo);
        }
        Ok(())
    }
}

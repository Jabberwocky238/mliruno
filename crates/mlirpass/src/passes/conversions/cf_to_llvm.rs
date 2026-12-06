//! `CfToLlvm`：cf 方言 → llvm 方言（对应 MLIR 的 `-convert-cf-to-llvm`）。
//!
//! - 先把各跳转的后继块的参数改成转换后的类型（[`LlvmTypes`]），还没转换的使用者经转换拿回原类型；
//! - `cf.br` / `cf.cond_br` / `cf.switch` → `llvm.br` / `llvm.cond_br` / `llvm.switch`，传给后继的值转成新类型；
//! - `cf.assert`：条件不成立时 `llvm.intr.trap` 后 `llvm.unreachable`（拆块；不往模块里加 `abort` 声明，
//!   这样一个函数的转换不碰函数之外，可以按函数并行）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split`]）。

use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, ValueId};
use mlirformat::dialects::{cf, llvm};
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, LlvmTypes, Split};
use crate::{Pass, PassCx, PassError};

/// cf → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct CfToLlvm {
    types: LlvmTypes,
}

impl CfToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

impl Pass for CfToLlvm {
    fn name(&self) -> &str {
        "convert-cf-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip))
    }
}

impl CfToLlvm {
    /// 一个任务：转换 `root` 内部（`skip` 的内部除外）的 cf op
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o).starts_with("cf.")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        // 后继块的参数先换类型
        let mut dests: Vec<BlockId> = ops.iter().flat_map(|&o| b.ssa.successors(o).to_vec()).collect();
        dests.sort_unstable();
        dests.dedup();
        for d in dests {
            for a in b.ssa.args(d).to_vec() {
                let to = self.types.convert(b.ssa.value_type(a));
                b.retype_arg(a, to);
            }
        }
        for o in ops {
            let at = At::Before(o);
            if let Some(x) = b.ssa.get::<cf::Br>(o) {
                let dest_operands = self.pass_to(&mut b, x.dest, &x.dest_operands, at);
                b.op(&llvm::BrOp { dest: x.dest, dest_operands, ..Default::default() }, at);
            } else if let Some(x) = b.ssa.get::<cf::CondBr>(o) {
                let true_dest_operands = self.pass_to(&mut b, x.true_dest, &x.true_dest_operands, at);
                let false_dest_operands = self.pass_to(&mut b, x.false_dest, &x.false_dest_operands, at);
                b.op(
                    &llvm::CondBrOp {
                        condition: x.condition,
                        true_dest: x.true_dest,
                        true_dest_operands,
                        false_dest: x.false_dest,
                        false_dest_operands,
                        branch_weights: x.branch_weights.clone(),
                        ..Default::default()
                    },
                    at,
                );
            } else if let Some(x) = b.ssa.get::<cf::Switch>(o) {
                self.switch(&mut b, &x, at);
            } else if let Some(x) = b.ssa.get::<cf::Assert>(o) {
                assert(&mut b, o, x.arg);
                continue;
            } else {
                continue;
            }
            b.ssa.erase(o);
        }
        if let Some(o) = Split::ops_within(ssa, root, skip).into_iter().find(|&o| ssa.name(o).starts_with("cf.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }

    /// 传给块 `dest` 的值转成它（已换过类型的）参数的类型
    fn pass_to(&self, b: &mut Build<'_, '_>, dest: BlockId, vs: &[ValueId], at: At) -> Vec<ValueId> {
        let args = b.ssa.args(dest).to_vec();
        vs.iter()
            .zip(args)
            .map(|(&v, a)| {
                let ty = b.ty(a);
                b.cast_to(v, &ty, at)
            })
            .collect()
    }

    fn switch(&self, b: &mut Build<'_, '_>, x: &cf::Switch, at: At) {
        let flag_ty = self.types.convert(b.ssa.value_type(x.flag));
        let value = b.cast_to(x.flag, &flag_ty, at);
        let default_operands = self.pass_to(b, x.default_destination, &x.default_operands, at);
        let sizes = x.case_operand_segments.dense_values().unwrap_or_default();
        let mut case_operands = Vec::with_capacity(x.case_operands.len());
        let mut k = 0usize;
        for (i, &d) in x.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            case_operands.extend(self.pass_to(b, d, &x.case_operands[k..k + n], at));
            k += n;
        }
        // 分支值的元素类型跟着换（`vector<Nxindex>` → `vector<Nxi64>`）
        let case_values = x.case_values.as_ref().map(|a| match a {
            Attribute::Builtin { name, body, ty } => Attribute::Builtin {
                name: name.clone(),
                body: body.clone(),
                ty: ty.as_ref().map(|t| self.types.convert(t)),
            },
            a => a.clone(),
        });
        b.op(
            &llvm::SwitchOp {
                value,
                default_operands,
                case_operands,
                case_values,
                case_operand_segments: x.case_operand_segments.clone(),
                default_destination: x.default_destination,
                case_destinations: x.case_destinations.clone(),
                ..Default::default()
            },
            at,
        );
    }
}

/// `cf.assert %c`：从它后面拆块，`llvm.cond_br %c, ^ok, ^fail`，`^fail` 里 trap + unreachable
fn assert(b: &mut Build<'_, '_>, op: OpId, cond: ValueId) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let region = b.ssa.block_parent(pre).expect("块在 region 里");
    let ok = match b.ssa.next_op(op) {
        Some(n) => b.ssa.split_block(n),
        None => {
            let i = b.index_of(pre) + 1;
            b.ssa.insert_block(region, i)
        }
    };
    let i = b.index_of(ok) + 1;
    let fail = b.ssa.insert_block(region, i);
    b.op(&llvm::Trap::default(), At::End(fail));
    b.op(&llvm::UnreachableOp::default(), At::End(fail));
    b.op(&llvm::CondBrOp { condition: cond, true_dest: ok, false_dest: fail, ..Default::default() }, At::Before(op));
    b.ssa.erase(op);
}

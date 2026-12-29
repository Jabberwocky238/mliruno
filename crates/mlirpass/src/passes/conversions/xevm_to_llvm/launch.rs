//! 启动配置与 subgroup 类 op → OpenCL 内建函数调用（上游 `LaunchConfigOpToOCLPattern`、
//! `SubgroupOpWorkitemOpToOCLPattern`）：结果不读写内存，调用带全 none 的 `memory_effects`

use alloc::vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlircontext::At;
use mlirformat::dialects::llvm;

use crate::passes::conversions::{Build, LlvmTypes};
use super::{FuncAttrs, device_call, mangle};

/// op 名 → （OpenCL 函数，维度；`None`：无参的 subgroup 类）
fn config(name: &str) -> Option<(&'static str, Option<i64>)> {
    Some(match name {
        "xevm.local_id.x" => ("get_local_id", Some(0)),
        "xevm.local_id.y" => ("get_local_id", Some(1)),
        "xevm.local_id.z" => ("get_local_id", Some(2)),
        "xevm.local_size.x" => ("get_local_size", Some(0)),
        "xevm.local_size.y" => ("get_local_size", Some(1)),
        "xevm.local_size.z" => ("get_local_size", Some(2)),
        "xevm.group_id.x" => ("get_group_id", Some(0)),
        "xevm.group_id.y" => ("get_group_id", Some(1)),
        "xevm.group_id.z" => ("get_group_id", Some(2)),
        "xevm.group_count.x" => ("get_num_groups", Some(0)),
        "xevm.group_count.y" => ("get_num_groups", Some(1)),
        "xevm.group_count.z" => ("get_num_groups", Some(2)),
        "xevm.lane_id" => ("get_sub_group_local_id", None),
        "xevm.subgroup_id" => ("get_sub_group_id", None),
        "xevm.subgroup_size" => ("get_sub_group_size", None),
        _ => return None,
    })
}

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, _t: &LlvmTypes) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let Some((base, dim)) = config(b.ssa.op(o).name()) else { return false };
    let [res] = b.ssa.op(o).results() else { return false };
    let ret = b.ty(*res);
    let fa = FuncAttrs { no_unwind: true, will_return: true, ..Default::default() };
    let call = match dim {
        Some(d) => {
            let i32t = Ty::I32;
            let h_res = i32t;
            let v = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(d.into(), Some(i32t.clone()))), res: h_res, ..Default::default() }, At::Before(o));
            device_call(b, o, &mangle(ctx, base, &[i32t.clone()], &[true]), Some(ret), &[i32t], vec![v], &[], fa, true)
        }
        None => device_call(b, o, &mangle(ctx, base, &[], &[]), Some(ret), &[], vec![], &[], fa, true),
    };
    let Some(c) = call else { return false };
    let r = b.ssa.op(c).results()[0];
    b.ssa.op_mut(o).replace(&[r]);
    true
}

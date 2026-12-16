//! 访存的公共选法（SPEC 清单 A，第 5 步）：`llvm.getelementptr` 的下标折叠。各目标只答两件事：类型布局（指针宽，
//! [`Isel::layout_ty`]）与一个动态下标怎么加进地址（[`Isel::gep_index`]：aarch64 `add x, x, w, lsl #s`、riscv
//! `slli` + `add`、x86 `lea [b + i·s]`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm;

use super::{Isel, IselTarget, Select, SelectRule};
use crate::RuleTable;
use crate::passes::{LlvmTy as Ty, parse_int};

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr：常量下标（含结构体字段偏移）合成一个常量偏移，动态下标按元素大小逐个加进基址
impl<'a> Select<'a> for llvm::GEPOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Attribute::Type(t) = &r.elem_type else { return false };
        let Some(elem) = E::layout_ty(t) else { return false };
        let Attribute::DenseArray { values, .. } = &r.raw_constant_indices else { return false };
        let Some(raw) = values.iter().map(|v| parse_int(v)).collect::<Option<Vec<i64>>>() else { return false };

        // 常量偏移，以及（动态下标，元素大小）
        let mut off: i64 = 0;
        let mut terms: Vec<(ValueId, i64)> = Vec::new();
        let mut dynamic = r.dynamic_indices.iter();
        let mut cur = &elem;
        for (i, &k) in raw.iter().enumerate() {
            let idx = if k == DYNAMIC {
                let Some(&v) = dynamic.next() else { return false };
                e.const_int(v).map_or(Err(v), Ok)
            } else {
                Ok(k)
            };
            let (scale, next) = if i == 0 {
                (cur.size() as i64, cur)
            } else if let Ty::Struct { .. } = cur {
                // 结构体字段的下标必须是常量
                let Ok(k) = idx else { return false };
                let Some(fo) = cur.field_offset(k as usize) else { return false };
                off += fo as i64;
                cur = cur.element(Some(k as usize)).expect("field_offset 已检查");
                continue;
            } else {
                let Some(next) = cur.element(None) else { return false };
                (next.size() as i64, next)
            };
            match idx {
                Ok(k) => off = off.wrapping_add(k.wrapping_mul(scale)),
                Err(v) => terms.push((v, scale)),
            }
            cur = next;
        }

        let Some(mut acc) = e.get(r.base) else { return false };
        for (v, scale) in terms {
            if scale == 0 {
                continue;
            }
            let Some(a) = e.gep_index(acc, v, scale) else { return false };
            acc = a;
        }
        if off != 0 {
            acc = e.add_imm(acc, off);
        }
        e.replace(op, &[acc]);
        true
    }
}

/// 访存的公共选法登记（第 5 步逐步加：现在是 getelementptr）
pub(crate) fn register_mem<T: IselTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::GEPOp>::new(target));
}

//! func 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `FuncOps.cpp`。报错同上游。

use alloc::string::String;

use mlircontext::{Interners, Ty, TypeData};

use crate::Constraint;

/// `func.call_indirect`：被调函数类型的参数、结果同实参、结果（ODS 的两条 `PredOpTrait`）
pub struct CalleeTypes;

impl Constraint<(Ty, &[Ty], &[Ty])> for CalleeTypes {
    fn check(itn: &Interners, (callee, args, results): (Ty, &[Ty], &[Ty])) -> Result<(), crate::VerifyMsg> {
        let TypeData::Function { inputs, results: want } = itn.ty_data(callee) else { return Ok(()) };
        if **inputs != *args {
            return Err(String::from("failed to verify that callee input types match argument types").into());
        }
        if **want != *results {
            return Err(String::from("failed to verify that callee result types match result types").into());
        }
        Ok(())
    }
}

//! 按无参 trait 位的通用检查（上游 `OpDefinition.cpp` 的 `OpTrait::impl::verify*`），文字同上游：`SameOperandsAndResultShape`、`Elementwise` 等。
//! `#[mlir::op]` 按 `traits(..)` 里有的位生成对 [`OpTypes`] 各方法的调用（SPEC 12.13）。

use alloc::{string::String, vec::Vec};

use mlircontext::{Dim, Interners, Ty};

use crate::shaped::Shaped;

/// 一个 op 的操作数类型与结果类型（按位置平铺）
pub struct OpTypes<'t> {
    pub itn: &'t Interners,
    pub operands: Vec<Ty>,
    pub results: Vec<Ty>,
}

impl OpTypes<'_> {
    fn all(&self) -> impl Iterator<Item = Ty> + '_ {
        self.operands.iter().chain(self.results.iter()).copied()
    }

    /// `SameTypeOperands`
    pub fn same_type_operands(&self) -> Result<(), String> {
        if self.operands.windows(2).any(|w| w[0] != w[1]) {
            return Err(String::from("requires all operands to have the same type"));
        }
        Ok(())
    }

    /// `SameOperandsShape`
    pub fn same_operands_shape(&self) -> Result<(), String> {
        if !Self::compatible_shapes(self.itn, self.operands.iter().copied()) {
            return Err(String::from("requires the same shape for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultShape`
    pub fn same_operands_and_result_shape(&self) -> Result<(), String> {
        if !Self::compatible_shapes(self.itn, self.all()) {
            return Err(String::from("requires the same shape for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsElementType`
    pub fn same_operands_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.itn, self.operands.iter().copied()) {
            return Err(String::from("requires the same element type for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultElementType`
    pub fn same_operands_and_result_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.itn, self.all()) {
            return Err(String::from("requires the same element type for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultType`：元素类型相同、形状相容
    pub fn same_operands_and_result_type(&self) -> Result<(), String> {
        if !(Self::same_elements(self.itn, self.all()) && Self::compatible_shapes(self.itn, self.all())) {
            return Err(String::from("requires the same type for all operands and results"));
        }
        Ok(())
    }

    /// 上游 `verifyCompatibleShapes`：都不是带形状的类型；或都带形状、秩相同（无秩的不比），每一维上静态的大小都相同
    pub fn compatible_shapes(itn: &Interners, types: impl Iterator<Item = Ty>) -> bool {
        let shapes: Vec<Option<Option<&[Dim]>>> = types.map(|t| Shaped::of(t, itn).map(|s| s.shape)).collect();
        if shapes.iter().all(Option::is_none) {
            return true;
        }
        if shapes.iter().any(Option::is_none) {
            return false;
        }
        let ranked: Vec<&[Dim]> = shapes.iter().filter_map(|s| s.flatten()).collect();
        let Some(first) = ranked.first() else { return true };
        if ranked.iter().any(|r| r.len() != first.len()) {
            return false;
        }
        (0..first.len()).all(|i| {
            let mut fixed = ranked.iter().map(|r| &r[i]).filter(|d| **d != Dim::Dynamic);
            fixed.next().is_none_or(|d| fixed.all(|x| x == d))
        })
    }

    fn same_elements(itn: &Interners, types: impl Iterator<Item = Ty>) -> bool {
        let elems: Vec<Ty> = types.map(|t| Shaped::elem_of(t, itn)).collect();
        elems.windows(2).all(|w| w[0] == w[1])
    }

    /// 上游 `verifyElementwise`：有非标量操作数就要有非标量结果（反之亦然），非标量的都要同形状
    pub fn elementwise(&self) -> Result<(), String> {
        let (operands, results) = (&self.operands[..], &self.results[..]);
        let vector_or_tensor = |t: &Ty| Shaped::of(*t, self.itn).is_some_and(|s| s.kind != mlircontext::ShapedKind::MemRef);
        let any_operand = operands.iter().any(vector_or_tensor);
        let any_result = results.iter().any(vector_or_tensor);
        if any_result && !any_operand {
            return Err(String::from("if a result is non-scalar, then at least one operand must be non-scalar"));
        }
        if any_operand && !any_result {
            return Err(String::from("if an operand is non-scalar, then there must be at least one non-scalar result"));
        }
        if !any_result {
            return Ok(());
        }
        if !results.iter().all(vector_or_tensor) {
            return Err(String::from("if an operand is non-scalar, then all results must be non-scalar"));
        }
        let mapped: Vec<Ty> = operands.iter().chain(results).filter(|t| vector_or_tensor(t)).copied().collect();
        let kind = |t: Ty| Shaped::of(t, self.itn).map(|s| s.kind);
        if !mapped.iter().all(|t| kind(*t) == kind(mapped[0])) || !Self::compatible_shapes(self.itn, mapped.iter().copied()) {
            return Err(String::from("all non-scalar operands/results must have the same shape and base type"));
        }
        Ok(())
    }
}

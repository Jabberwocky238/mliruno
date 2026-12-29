use alloc::vec::Vec;


use crate::mlir;

/// 上游 `LayoutAttr` 各项的名字，按声明顺序
const KEYS: [&str; 6] = ["sg_layout", "sg_data", "inst_data", "lane_layout", "lane_data", "order"];

/// `#xegpu.layout<..>`：各项是整数数组，没写的为 `None`
#[mlir::attr(
    "xegpu.layout",
    format = "`<` struct(sg_layout = ints($sg_layout), sg_data = ints($sg_data), inst_data = ints($inst_data), lane_layout = ints($lane_layout), lane_data = ints($lane_data), order = ints($order)) `>`"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutAttr {
    pub sg_layout: Option<Vec<i64>>,
    pub sg_data: Option<Vec<i64>>,
    pub inst_data: Option<Vec<i64>>,
    pub lane_layout: Option<Vec<i64>>,
    pub lane_data: Option<Vec<i64>>,
    pub order: Option<Vec<i64>>,
}

impl LayoutAttr {
    /// 各项（名字，值），按声明顺序
    pub fn fields(&self) -> [(&'static str, &Option<Vec<i64>>); 6] {
        [(KEYS[0], &self.sg_layout), (KEYS[1], &self.sg_data), (KEYS[2], &self.inst_data), (KEYS[3], &self.lane_layout), (KEYS[4], &self.lane_data), (KEYS[5], &self.order)]
    }

    /// 同 [`LayoutAttr::fields`]，可改
    pub fn fields_mut(&mut self) -> [(&'static str, &mut Option<Vec<i64>>); 6] {
        [
            (KEYS[0], &mut self.sg_layout),
            (KEYS[1], &mut self.sg_data),
            (KEYS[2], &mut self.inst_data),
            (KEYS[3], &mut self.lane_layout),
            (KEYS[4], &mut self.lane_data),
            (KEYS[5], &mut self.order),
        ]
    }

    /// 按名字取一项
    pub fn field(&self, key: &str) -> Option<&[i64]> {
        self.fields().into_iter().find(|(k, _)| *k == key).and_then(|(_, v)| v.as_deref())
    }

    /// 一项都没有
    pub fn is_empty(&self) -> bool {
        self.fields().iter().all(|(_, v)| v.is_none())
    }
}

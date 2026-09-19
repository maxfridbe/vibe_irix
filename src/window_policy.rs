//! Window constraints shared by native chrome and scripted windows.
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Policy {
    pub visible: bool,
    pub resizable: bool,
    pub min_size: [f32; 2],
    pub max_size: [f32; 2],
    pub modal: bool,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            visible: true,
            resizable: true,
            min_size: [260., 160.],
            max_size: [100_000., 100_000.],
            modal: false,
        }
    }
}

impl Policy {
    pub fn valid(&self) -> bool {
        self.min_size.iter().zip(self.max_size).all(|(min, max)| {
            min.is_finite() && max.is_finite() && *min >= 1. && max <= 100_000. && *min <= max
        })
    }
}

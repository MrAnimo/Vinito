use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wine {
    pub id: Uuid,
    pub name: String,
    pub winery: String,
    pub vintage: Option<u16>,
    pub region: Option<String>,
    pub notes: Option<String>,
}

impl Wine {
    pub fn new(
        name: impl Into<String>,
        winery: impl Into<String>,
        vintage: Option<u16>,
        region: Option<String>,
        notes: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            winery: winery.into(),
            vintage,
            region,
            notes,
        }
    }
}
//! تقدّم التلميذ: الدروس المنجزة، أفضل النتائج، والنقاط. يُحفظ في localStorage.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "mutawassit.progress.v1";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    #[serde(default)]
    pub done: BTreeSet<String>,
    #[serde(default)]
    pub best: BTreeMap<String, u32>,
    #[serde(default)]
    pub points: u32,
}

impl Progress {
    pub fn load() -> Progress {
        storage()
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let (Some(s), Ok(j)) = (storage(), serde_json::to_string(self)) {
            let _ = s.set_item(KEY, &j);
        }
    }

    /// يسجل نتيجة ويعيد true إذا كانت رقمًا قياسيًا جديدًا
    pub fn record(&mut self, key: &str, score: u32) -> bool {
        let best = self.best.entry(key.to_string()).or_insert(0);
        if score > *best {
            *best = score;
            true
        } else {
            false
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

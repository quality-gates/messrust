use std::collections::HashMap;

pub struct Cache {
    hits: usize,
    names: HashMap<String, u32>,
    label: String,
    limit: usize,
}

impl Cache {
    pub fn get(&self, key: &str) -> Option<u32> {
        let Some(value) = self.names.get(key) else {
            return None;
        };
        Some(*value)
    }

    pub fn describe(&self) -> String {
        let Self { label, .. } = self;
        format!("{label}")
    }

    pub fn bump(&mut self) {
        self.hits += 1;
    }

    pub fn full(&self) -> bool {
        matches!(self.names.len(), n if n >= self.limit)
    }

    fn helper(x: u32) -> u32 {
        x + 1
    }

    pub fn map_all(&self) -> Vec<u32> {
        self.names.values().copied().map(Self::helper).collect()
    }
}

pub fn closures(items: &[u32]) -> u32 {
    let offset = 3;
    let scale = 2;
    items.iter().map(|item| item * scale + offset).sum()
}

pub fn macros() {
    let width = 4;
    let name = "x";
    let count = 3;
    let msg = format!("{name:>width$} {}", count);
    assert!(!msg.is_empty(), "{msg}");
}

pub async fn fetch(id: u32) -> u32 {
    let doubled = id * 2;
    async move { doubled }.await
}

pub fn labelled(list: &[u32]) -> u32 {
    let found = 'search: loop {
        for entry in list {
            if let 3 | 4 = entry {
                break 'search *entry;
            }
        }
        break 0;
    };
    found
}

pub fn chain(v: Option<u32>) -> u32 {
    if let Some(inner) = v && inner > 2 { inner } else { 0 }
}

//! Optional Era Script UDF registry for calc (Phase D / ADR-0032).
//! Enabled via feature `script-udf`. Not a VBA runtime.

use std::collections::HashMap;
use std::sync::Arc;

/// Pure UDF: evaluated arg cell strings → result string (Excel-ish display).
pub type UdfFn = Arc<dyn Fn(&[String]) -> String + Send + Sync>;

#[derive(Default, Clone)]
pub struct UdfRegistry {
    map: HashMap<String, UdfFn>,
}

impl UdfRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F>(&mut self, name: &str, f: F)
    where
        F: Fn(&[String]) -> String + Send + Sync + 'static,
    {
        self.map
            .insert(name.trim().to_ascii_uppercase(), Arc::new(f));
    }

    pub fn call(&self, name: &str, args: &[String]) -> Option<String> {
        let key = name.trim().to_ascii_uppercase();
        self.map.get(&key).map(|f| f(args))
    }

    pub fn contains(&self, name: &str) -> bool {
        self.map
            .contains_key(&name.trim().to_ascii_uppercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::recalc_with_udfs;
    use crate::model::EratSheet;

    #[test]
    fn mycost_udf_via_registry() {
        let mut reg = UdfRegistry::new();
        reg.register("MyCost", |args| {
            let qty: f64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            format!("{}", qty * 1.2)
        });
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("B1", "", "=MyCost(A1)");
        recalc_with_udfs(&mut s, &reg);
        assert_eq!(s.cells["B1"].value, "12");
    }
}

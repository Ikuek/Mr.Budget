//! Budget calculation (pure logic). Design doc "FE: services/budget_calc.rs".
//! Aggregates transaction->line-item->category assignment per row to compute the derived values each view uses.
//! (1) Unit tests live in the same file in `#[cfg(test)] mod tests`.

use crate::models::Budget;

/// Derived impact for one category.
#[derive(Clone, Debug, PartialEq)]
pub struct CatImpact {
    pub id: String,
    pub name: String,
    pub budgeted: f64,
    pub spent: f64,
    pub avail: f64,
    pub pct: f64,
    pub over: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupImpact {
    pub group: String,
    pub cats: Vec<CatImpact>,
}

/// Derived values for one category (available = budgeted - spent, pct = spent/budgeted).
pub fn cat_impact(name: &str, budgeted: f64, spent: f64) -> CatImpact {
    let spent = spent.max(0.0);
    let avail = budgeted - spent;
    let pct = if budgeted > 0.0 {
        spent / budgeted
    } else if spent > 0.0 {
        1.5
    } else {
        0.0
    };
    CatImpact {
        id: String::new(),
        name: name.to_string(),
        budgeted,
        spent,
        avail,
        pct,
        over: avail < -0.005,
    }
}

pub fn impact(budget: &Budget) -> Vec<GroupImpact> {
    budget
        .groups
        .iter()
        .map(|g| GroupImpact {
            group: g.name.clone(),
            cats: g
                .categories
                .iter()
                .map(|c| {
                    let mut ci = cat_impact(&c.name, c.budgeted, c.spent);
                    ci.id = c.id.clone();
                    ci
                })
                .collect(),
        })
        .collect()
}

fn all_cats(budget: &Budget) -> impl Iterator<Item = &crate::models::Category> {
    budget.groups.iter().flat_map(|g| g.categories.iter())
}

pub fn max_budget(budget: &Budget) -> f64 {
    all_cats(budget).map(|c| c.budgeted).fold(0.0_f64, f64::max)
}

pub fn total_spent(budget: &Budget) -> f64 {
    all_cats(budget).map(|c| c.spent.max(0.0)).sum()
}

pub fn total_budget(budget: &Budget) -> f64 {
    all_cats(budget).map(|c| c.budgeted).sum()
}

pub fn pct_of_budget(budget: &Budget) -> i64 {
    let tb = total_budget(budget);
    if tb <= 0.0 {
        0
    } else {
        (total_spent(budget) / tb * 100.0).round() as i64
    }
}

/// `(id, name)` list (for category selection in line-item review).
pub fn category_options(budget: &Budget) -> Vec<(String, String)> {
    all_cats(budget)
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect()
}

/// Whole-number percent (equivalent to JS `Math.round(pct*100)`).
pub fn pct_round(pct: f64) -> i64 {
    (pct * 100.0).round() as i64
}

/// `$1,234.56` (negatives as `-$…`).
pub fn fmt(n: f64) -> String {
    let neg = n < 0.0;
    let cents = (n.abs() * 100.0).round() as i64;
    let dollars = cents / 100;
    let frac = cents % 100;
    format!(
        "{}{}.{:02}",
        if neg { "-$" } else { "$" },
        group_thousands(dollars),
        frac
    )
}

fn group_thousands(n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut chunks: Vec<i64> = Vec::new();
    let mut v = n;
    while v > 0 {
        chunks.push(v % 1000);
        v /= 1000;
    }
    chunks.reverse();
    let mut s = chunks[0].to_string();
    for c in &chunks[1..] {
        s.push_str(&format!(",{:03}", c));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_formats_currency_with_thousands() {
        assert_eq!(fmt(2150.0), "$2,150.00");
        assert_eq!(fmt(612.18), "$612.18");
        assert_eq!(fmt(0.0), "$0.00");
        assert_eq!(fmt(-12.4), "-$12.40");
        assert_eq!(fmt(1234567.5), "$1,234,567.50");
    }

    #[test]
    fn cat_impact_marks_overspend() {
        let hobbies = cat_impact("Hobbies", 90.0, 102.40);
        assert!(hobbies.over);
        assert_eq!(pct_round(hobbies.pct), 114);
        assert!((hobbies.avail - (-12.40)).abs() < 1e-9);

        let groceries = cat_impact("Groceries", 800.0, 612.18);
        assert!(!groceries.over);
        assert_eq!(pct_round(groceries.pct), 77);
    }

    #[test]
    fn zero_budget_with_spend_is_over() {
        let c = cat_impact("X", 0.0, 5.0);
        assert!(c.over);
        assert_eq!(c.pct, 1.5);
    }
}

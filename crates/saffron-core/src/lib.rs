//! Pure-Rust menu + order estimator. Menu items/prices are SAMPLE content (categories are from the storefront banner).

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub price_inr: u32,
    pub veg: bool,
}

pub const MENU: &[Item] = &[
    Item {
        id: 1,
        name: "Chicken Tikka",
        category: "Tandoor",
        price_inr: 220,
        veg: false,
    },
    Item {
        id: 2,
        name: "Paneer Tikka",
        category: "Tandoor",
        price_inr: 200,
        veg: true,
    },
    Item {
        id: 3,
        name: "Tandoori Chicken (Half)",
        category: "Tandoor",
        price_inr: 250,
        veg: false,
    },
    Item {
        id: 4,
        name: "Butter Chicken",
        category: "Indian",
        price_inr: 260,
        veg: false,
    },
    Item {
        id: 5,
        name: "Paneer Butter Masala",
        category: "Indian",
        price_inr: 220,
        veg: true,
    },
    Item {
        id: 6,
        name: "Chilli Chicken",
        category: "Chinese",
        price_inr: 200,
        veg: false,
    },
    Item {
        id: 7,
        name: "Veg Hakka Noodles",
        category: "Chinese",
        price_inr: 130,
        veg: true,
    },
    Item {
        id: 8,
        name: "Mutton Biryani",
        category: "Biryani",
        price_inr: 280,
        veg: false,
    },
    Item {
        id: 9,
        name: "Chicken Biryani",
        category: "Biryani",
        price_inr: 190,
        veg: false,
    },
    Item {
        id: 10,
        name: "Butter Naan",
        category: "Breads",
        price_inr: 40,
        veg: true,
    },
];

/// Items in a category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static Item> {
    MENU.iter()
        .filter(|i| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || i.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Sum of item prices for a comma-separated id list ("1,1,4"). Unknown ids are ignored.
pub fn order_total(ids_csv: &str) -> u32 {
    ids_csv
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .filter_map(|id| MENU.iter().find(|i| i.id == id))
        .map(|i| i.price_inr)
        .sum()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON (no dependencies) for a category.
pub fn menu_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|i| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"price\":{},\"veg\":{}}}",
                i.id,
                esc(i.name),
                esc(i.category),
                i.price_inr,
                i.veg
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

pub const NAME: &str = "Saffron Grill";
pub const CATEGORY: &str = "Mughlai restaurant";
pub const PHONE: &str = "082505 69969";
pub const HOURS: &str = "11 AM - 11 PM";
pub const PLUS_CODE: &str = "H89P+V7 Durgapur, West Bengal";
pub const RATING: &str = "4.0";
pub const ADDRESS: &str = "Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_menu() {
        assert_eq!(by_category("All").len(), MENU.len());
        assert_eq!(by_category("").len(), MENU.len());
    }
    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("chinese").len(), 2);
        assert!(by_category("nope").is_empty());
    }
    #[test]
    fn total_sums_and_ignores_bad_ids() {
        assert_eq!(order_total("1,10,10"), 220 + 80);
        assert_eq!(order_total("99,x,,7"), 130);
        assert_eq!(order_total(""), 0);
    }
    #[test]
    fn ids_are_unique() {
        for i in MENU {
            assert_eq!(MENU.iter().filter(|j| j.id == i.id).count(), 1);
        }
    }
    #[test]
    fn json_shape() {
        let j = menu_json("Breads");
        assert_eq!(
            j,
            "[{\"id\":10,\"name\":\"Butter Naan\",\"category\":\"Breads\",\"price\":40,\"veg\":true}]"
        );
        assert_eq!(menu_json("zzz"), "[]");
    }
    #[test]
    fn listing_details_from_maps() {
        assert_eq!(PHONE, "082505 69969");
        assert_eq!(NAME, "Saffron Grill");
        assert!(ADDRESS.contains("Durgapur") && ADDRESS.contains("713206"));
    }
}

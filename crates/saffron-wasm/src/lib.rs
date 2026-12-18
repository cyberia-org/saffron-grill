use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn menu_json(category: &str) -> String {
    saffron_core::menu_json(category)
}

#[wasm_bindgen]
pub fn order_total(ids_csv: &str) -> u32 {
    saffron_core::order_total(ids_csv)
}

#[wasm_bindgen]
pub fn address() -> String {
    saffron_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn phone() -> String {
    saffron_core::PHONE.to_string()
}

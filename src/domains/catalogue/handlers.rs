// src/domains/catalogue/handlers.rs
use askama_axum::Template;

use crate::domains::format::naira;

// ---------- items ----------

// one product or service in the catalogue
pub struct Item {
    pub name: &'static str,
    pub sku: &'static str,
    pub unit: &'static str,
    pub category: &'static str,
    pub icon: &'static str,
    pub is_service: bool,
    pub price: u32,
    pub price_note: &'static str,
    pub cost: u32,
    pub stock: u32,
    pub min_stock: u32,
}

impl Item {
    // selling price with the naira sign and commas
    pub fn price_text(&self) -> String {
        naira(self.price) // no semicolon
    }

    // cost price with the naira sign and commas
    pub fn cost_text(&self) -> String {
        naira(self.cost) // no semicolon
    }

    // profit as a percentage of the selling price, one decimal, for example 14.6%
    pub fn margin_text(&self) -> String {
        if self.price == 0 {
            return String::from("0.0%");
        }

        let profit = self.price.saturating_sub(self.cost) as u64;
        let tenths = profit * 1000 / self.price as u64;

        format!("{}.{}%", tenths / 10, tenths % 10) // no semicolon
    }

    // service, out, low or in
    pub fn stock_state(&self) -> &'static str {
        if self.is_service {
            "service"
        } else if self.stock == 0 {
            "out"
        } else if self.stock <= self.min_stock {
            "low"
        } else {
            "in"
        } // no semicolon
    }

    // the words on the stock chip
    pub fn state_label(&self) -> &'static str {
        match self.stock_state() {
            "out" => "Out of Stock",
            "low" => "Low Stock",
            _ => "In Stock",
        } // no semicolon
    }

    // colour of the stock number
    pub fn state_text(&self) -> &'static str {
        match self.stock_state() {
            "out" => "text-error",
            "low" => "text-warning",
            _ => "text-text",
        } // no semicolon
    }

    // colours of the stock chip
    pub fn state_chip(&self) -> &'static str {
        match self.stock_state() {
            "out" => "bg-error-container text-error",
            "low" => "bg-accent-soft text-warning",
            _ => "bg-surface-container text-success",
        } // no semicolon
    }

    // colour of the stock bar
    pub fn state_bar(&self) -> &'static str {
        match self.stock_state() {
            "out" => "bg-error",
            "low" => "bg-warning",
            _ => "bg-success",
        } // no semicolon
    }

    // how full the bar is, five times the minimum counts as a full bar
    pub fn bar_percent(&self) -> u32 {
        if self.min_stock == 0 {
            return 100;
        }

        (self.stock * 100 / (self.min_stock * 5)).min(100) // no semicolon
    }
}

// makes the sample items for the table
fn mock_items() -> Vec<Item> {
    vec![
        Item { name: "Mama Gold Pure Rice", sku: "PRD-001", unit: "50kg Bag", category: "Grains & Flours", icon: "grain", is_service: false, price: 72000, price_note: "per bag", cost: 61500, stock: 48, min_stock: 10 },
        Item { name: "Grand Pure Soya Oil", sku: "PRD-008", unit: "25L Jerrycan", category: "Edible Oils", icon: "oil_barrel", is_service: false, price: 38500, price_note: "per can", cost: 31000, stock: 6, min_stock: 10 },
        Item { name: "Golden Penny Semovita", sku: "PRD-014", unit: "10kg x 5 Bundle", category: "Grains & Flours", icon: "bakery_dining", is_service: false, price: 24000, price_note: "per bundle", cost: 19800, stock: 0, min_stock: 8 },
        Item { name: "Dangote Sugar Refined", sku: "PRD-022", unit: "50kg Bag", category: "Packaged Foods", icon: "shopping_bag", is_service: false, price: 68000, price_note: "per bag", cost: 58000, stock: 115, min_stock: 20 },
        Item { name: "Forklift & Pallet Jack Rental", sku: "SRV-003", unit: "Per Day (8 Hrs)", category: "Equipment Rental", icon: "precision_manufacturing", is_service: true, price: 35000, price_note: "daily rate", cost: 12000, stock: 0, min_stock: 0 },
        Item { name: "Intra-State Delivery (Mainland)", sku: "SRV-009", unit: "Per Trip", category: "Logistics & Delivery", icon: "local_shipping", is_service: true, price: 7500, price_note: "standard trip", cost: 4000, stock: 0, min_stock: 0 },
        Item { name: "Bulk Offloading & Stacking", sku: "SRV-015", unit: "Per Ton", category: "Warehouse & Labour", icon: "group_work", is_service: true, price: 15000, price_note: "per metric ton", cost: 9500, stock: 0, min_stock: 0 },
    ] // no semicolon
}

// ---------- categories ----------

// one group of items
pub struct Category {
    pub name: &'static str,
    pub scope: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub items: u32,
    pub note: &'static str,
}

// makes the sample categories for the categories tab
fn mock_categories() -> Vec<Category> {
    vec![
        Category { name: "Grains & Flours", scope: "Products only", description: "Rice, semovita, wheat, beans, maize and cereal flours.", icon: "grain", items: 34, note: "₦7.4M stock" },
        Category { name: "Edible Oils", scope: "Products only", description: "Vegetable oil, palm oil and soya oil jerrycans.", icon: "oil_barrel", items: 18, note: "₦3.2M stock" },
        Category { name: "Packaged Foods", scope: "Products only", description: "Sugar, pasta, canned tomatoes and other packed goods.", icon: "shopping_bag", items: 28, note: "₦4.1M stock" },
        Category { name: "Equipment Rental", scope: "Services only", description: "Forklifts, pallet jacks, scales and generator leasing.", icon: "precision_manufacturing", items: 11, note: "Recurring tariffs" },
        Category { name: "Logistics & Delivery", scope: "Services only", description: "Haulage, port runs, truck dispatch and courier trips.", icon: "local_shipping", items: 14, note: "Route based" },
        Category { name: "Warehouse & Labour", scope: "Services only", description: "Offloading, container stuffing and pallet wrapping.", icon: "engineering", items: 11, note: "Hourly or tonnage" },
    ] // no semicolon
}

// ---------- pages ----------

// the products and services page
#[derive(Template)]
#[template(path = "catalogue/index.html")]
pub struct IndexPage {
    pub active: &'static str,
    pub items: Vec<Item>,
    pub categories: Vec<Category>,
    pub total_items: u32,
    pub product_count: u32,
    pub service_count: u32,
    pub valuation: String,
    pub low_count: u32,
    pub out_count: u32,
}

// the add item page
#[derive(Template)]
#[template(path = "catalogue/new.html")]
pub struct NewItemPage {
    pub active: &'static str,
    pub categories: Vec<&'static str>,
    pub units: Vec<&'static str>,
    pub next_sku: &'static str,
}

// shows the products and services page
pub async fn index() -> IndexPage {
    IndexPage {
        active: "catalogue",
        items: mock_items(),
        categories: mock_categories(),
        total_items: 148,
        product_count: 112,
        service_count: 36,
        valuation: naira(14_850_000),
        low_count: 8,
        out_count: 3,
    } // no semicolon
}

// shows the add item page
pub async fn new_item() -> NewItemPage {
    NewItemPage {
        active: "catalogue",
        categories: vec![
            "Grains & Flours",
            "Edible Oils",
            "Packaged Foods",
            "Equipment Rental",
            "Logistics & Delivery",
            "Warehouse & Labour",
        ],
        units: vec![
            "Bag (50kg)",
            "Jerrycan (25L)",
            "Pack",
            "Carton",
            "Kilogram",
            "Per Hour",
            "Per Day",
            "Per Trip",
            "Metric Ton",
            "Flat Fee",
        ],
        next_sku: "PRD-029",
    } // no semicolon
}

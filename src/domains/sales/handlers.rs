use crate::domains::format::naira;
use askama_axum::Template;

// stock at or below this number shows as low
const LOW_STOCK_LIMIT: u32 = 5;

// ---------- new sale ----------

// one product or service on the till, services have no stock
pub struct PosItem {
    pub name: &'static str,
    pub code: &'static str,
    pub category: &'static str,
    pub price: u32,
    pub is_service: bool,
    pub stock: u32,
    pub unit: &'static str,
    pub in_cart: bool,
}

impl PosItem {
    // the selling price written in naira
    pub fn price_text(&self) -> String {
        naira(self.price)
    }

    // true when stock is at or below the low limit
    pub fn is_low(&self) -> bool {
        !self.is_service && self.stock <= LOW_STOCK_LIMIT
    }

    // the stock line shown on the card
    pub fn stock_text(&self) -> String {
        if self.is_service {
            return String::from("Service, no stock");
        }
        if self.is_low() {
            return format!("Low stock, {} {} left", self.stock, self.unit);
        }
        format!("In stock, {} {}", self.stock, self.unit)
    }
}

// one line in the cart
pub struct CartLine {
    pub name: &'static str,
    pub unit_price: u32,
    pub qty: u32,
    pub note: &'static str,
}

impl CartLine {
    // the price of one unit in naira
    pub fn price_text(&self) -> String {
        naira(self.unit_price)
    }

    // quantity times unit price in naira
    pub fn total_text(&self) -> String {
        naira(self.unit_price * self.qty)
    }
}

// adds up every line in the cart
fn cart_total(lines: &[CartLine]) -> u32 {
    lines.iter().map(|line| line.unit_price * line.qty).sum()
}

// the mock items shown on the till
fn mock_items() -> Vec<PosItem> {
    vec![
        PosItem { name: "Mama Gold Pure Rice 50kg", code: "PRD-001", category: "Grains and flours", price: 72000, is_service: false, stock: 4, unit: "bags", in_cart: false },
        PosItem { name: "Dangote Sugar Refined 50kg", code: "PRD-022", category: "Sugar and sweeteners", price: 68500, is_service: false, stock: 115, unit: "bags", in_cart: false },
        PosItem { name: "Golden Penny Semovita 10kg", code: "PRD-014", category: "Grains and pasta", price: 14200, is_service: false, stock: 72, unit: "bundles", in_cart: false },
        PosItem { name: "Grand Pure Soya Oil (25L)", code: "PRD-008", category: "Edible oils", price: 40000, is_service: false, stock: 39, unit: "cans", in_cart: true },
        PosItem { name: "Express Delivery (Mainland)", code: "SRV-003", category: "Services", price: 5000, is_service: true, stock: 0, unit: "", in_cart: true },
        PosItem { name: "Offloading and Handling", code: "SRV-012", category: "Services", price: 3500, is_service: true, stock: 0, unit: "", in_cart: false },
        PosItem { name: "Indomie Super Pack x40", code: "PRD-044", category: "Packaged provisions", price: 18500, is_service: false, stock: 120, unit: "cartons", in_cart: false },
        PosItem { name: "Gino Tomato Paste 70g x50", code: "PRD-045", category: "Condiments", price: 12000, is_service: false, stock: 4, unit: "cartons", in_cart: false },
    ]
}

// the mock cart, one oil and one delivery
fn mock_cart() -> Vec<CartLine> {
    vec![
        CartLine { name: "Grand Pure Soya Oil (25L)", unit_price: 40000, qty: 1, note: "39 cans in stock" },
        CartLine { name: "Express Delivery (Mainland)", unit_price: 5000, qty: 1, note: "Service, no stock" },
    ]
}

#[derive(Template)]
#[template(path = "sales/new.html")]
pub struct NewSalePage {
    pub active: &'static str,
    pub items: Vec<PosItem>,
    pub cart: Vec<CartLine>,
    pub total_text: String,
    pub count: usize,
    pub sale_no: &'static str,
    pub cashier: &'static str,
    pub total_raw: u32,
    pub half_raw: u32,
    pub half_text: String,
    pub balance_text: String,
}

// the till page where a sale is built
pub async fn new_sale_page() -> NewSalePage {
    let items = mock_items();
    let cart = mock_cart();
    let total = cart_total(&cart);
    let count = cart.len();

    NewSalePage {
        active: "sales",
        items,
        cart,
        total_text: naira(total),
        count,
        sale_no: "TL-000125",
        cashier: "Chinedu Eze",
        total_raw: total,
        half_raw: total / 2,
        half_text: naira(total / 2),
        balance_text: naira(total - 30000),
    }
}

// ---------- receipt ----------

// the amount the customer paid on the mock sale
const PAID_AMOUNT: u32 = 30000;

// what the customer already owed before this sale
const PREVIOUS_DEBT: u32 = 20000;

// one line on the receipt
pub struct ReceiptLine {
    pub name: &'static str,
    pub detail: &'static str,
    pub qty: u32,
    pub unit_price: u32,
    pub is_service: bool,
}

impl ReceiptLine {
    // the price of one unit in naira
    pub fn price_text(&self) -> String {
        naira(self.unit_price)
    }

    // quantity times unit price in naira
    pub fn total_text(&self) -> String {
        naira(self.unit_price * self.qty)
    }
}

// the lines of the mock receipt
fn receipt_lines() -> Vec<ReceiptLine> {
    vec![
        ReceiptLine { name: "Grand Pure Soya Oil (25L)", detail: "PRD-008", qty: 1, unit_price: 40000, is_service: false },
        ReceiptLine { name: "Express Delivery (Mainland)", detail: "SRV-003", qty: 1, unit_price: 5000, is_service: true },
    ]
}

// adds up every line on the receipt
fn receipt_total(lines: &[ReceiptLine]) -> u32 {
    lines.iter().map(|line| line.unit_price * line.qty).sum()
}

#[derive(Template)]
#[template(path = "sales/receipt.html")]
pub struct ReceiptPage {
    pub active: &'static str,
    pub receipt_no: &'static str,
    pub date_text: &'static str,
    pub cashier: &'static str,
    pub customer: &'static str,
    pub customer_phone: &'static str,
    pub due_text: &'static str,
    pub lines: Vec<ReceiptLine>,
    pub total_text: String,
    pub paid_text: String,
    pub balance_text: String,
    pub has_balance: bool,
    pub previous_text: String,
    pub owed_now_text: String,
    pub whatsapp_link: &'static str,
}

// the receipt shown after a sale is completed
pub async fn receipt_page() -> ReceiptPage {
    let lines = receipt_lines();
    let total = receipt_total(&lines);
    let balance = total - PAID_AMOUNT;

    ReceiptPage {
        active: "sales",
        receipt_no: "TL-000124",
        date_text: "15 May 2025, 14:48",
        cashier: "Chinedu Eze",
        customer: "Ngozi Eze",
        customer_phone: "+234 802 345 6789",
        due_text: "29 May 2025",
        lines,
        total_text: naira(total),
        paid_text: naira(PAID_AMOUNT),
        balance_text: naira(balance),
        has_balance: balance > 0,
        previous_text: naira(PREVIOUS_DEBT),
        owed_now_text: naira(PREVIOUS_DEBT + balance),
        whatsapp_link: "https://wa.me/2348023456789?text=Hello%20Ngozi%2C%20here%20is%20your%20receipt%20TL-000124",
    }
}

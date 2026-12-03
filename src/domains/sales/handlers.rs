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

// ---------- sales history ----------

// figures for the period shown at the top of the history page
const PERIOD_SALES: u32 = 4_850_000;
const PERIOD_CASH: u32 = 3_920_000;
const PERIOD_CREDIT: u32 = 930_000;
const PERIOD_VOID_AMOUNT: u32 = 115_000;

// how many sales fall in each status for the period
const COUNT_ALL: u32 = 128;
const COUNT_PAID: u32 = 94;
const COUNT_PART: u32 = 18;
const COUNT_UNPAID: u32 = 13;
const COUNT_VOID: u32 = 3;

// one sale in the history, status is paid, part, unpaid or void
pub struct SaleRow {
    pub number: &'static str,
    pub date: &'static str,
    pub time: &'static str,
    pub customer: &'static str,
    pub walk_in: bool,
    pub total: u32,
    pub paid: u32,
    pub status: &'static str,
    pub staff: &'static str,
    pub staff_initials: &'static str,
    pub void_note: &'static str,
}

impl SaleRow {
    // the sale total in naira
    pub fn total_text(&self) -> String {
        naira(self.total)
    }

    // the amount paid in naira
    pub fn paid_text(&self) -> String {
        naira(self.paid)
    }

    // the unpaid part in naira, a void sale owes nothing
    pub fn balance_text(&self) -> String {
        if self.is_void() {
            return naira(0);
        }
        naira(self.total - self.paid)
    }

    // true when the sale was voided
    pub fn is_void(&self) -> bool {
        self.status == "void"
    }

    // true when part or all of the sale is still unpaid
    pub fn has_balance(&self) -> bool {
        self.status == "part" || self.status == "unpaid"
    }

    // the words shown on the status chip
    pub fn status_label(&self) -> &'static str {
        match self.status {
            "paid" => "Paid",
            "part" => "Part-paid",
            "unpaid" => "Unpaid",
            _ => "Void",
        }
    }

    // the colours of the status chip
    pub fn chip_class(&self) -> &'static str {
        match self.status {
            "paid" => "bg-success/10 text-success",
            "part" => "bg-accent-soft text-warning",
            "unpaid" => "bg-error-container text-error",
            _ => "bg-surface-container-highest text-text-muted",
        }
    }

    // the colour of the small dot on the status chip
    pub fn dot_class(&self) -> &'static str {
        match self.status {
            "paid" => "bg-success",
            "part" => "bg-warning",
            "unpaid" => "bg-error",
            _ => "bg-text-muted",
        }
    }
}

// the mock sales shown in the history
fn mock_sales() -> Vec<SaleRow> {
    vec![
        SaleRow { number: "TL-000124", date: "15 May 2025", time: "14:48", customer: "Ngozi Eze", walk_in: false, total: 45000, paid: 30000, status: "part", staff: "Chinedu Eze", staff_initials: "CE", void_note: "" },
        SaleRow { number: "TL-000123", date: "15 May 2025", time: "13:12", customer: "Musa Bello", walk_in: false, total: 72000, paid: 72000, status: "paid", staff: "Blessing Okon", staff_initials: "BO", void_note: "" },
        SaleRow { number: "TL-000121", date: "15 May 2025", time: "11:05", customer: "Walk-in customer", walk_in: true, total: 14200, paid: 14200, status: "paid", staff: "Chinedu Eze", staff_initials: "CE", void_note: "" },
        SaleRow { number: "TL-000120", date: "15 May 2025", time: "09:30", customer: "Ade Stores Wholesale", walk_in: false, total: 180000, paid: 0, status: "unpaid", staff: "Chinedu Eze", staff_initials: "CE", void_note: "" },
        SaleRow { number: "TL-000119", date: "14 May 2025", time: "16:20", customer: "Emeka Okafor", walk_in: false, total: 55000, paid: 0, status: "void", staff: "Adaeze Obi", staff_initials: "AO", void_note: "Voided by Adaeze Obi: duplicate entry" },
    ]
}

// the share of the period sales that was collected, one decimal place
fn collected_percent(cash: u32, total: u32) -> String {
    format!("{:.1}", cash as f64 * 100.0 / total as f64)
}

#[derive(Template)]
#[template(path = "sales/history.html")]
pub struct HistoryPage {
    pub active: &'static str,
    pub rows: Vec<SaleRow>,
    pub sales_text: String,
    pub cash_text: String,
    pub credit_text: String,
    pub void_text: String,
    pub collected: String,
    pub count_all: u32,
    pub count_paid: u32,
    pub count_part: u32,
    pub count_unpaid: u32,
    pub count_void: u32,
}

// the list of every sale with its payment status
pub async fn history_page() -> HistoryPage {
    HistoryPage {
        active: "sales",
        rows: mock_sales(),
        sales_text: naira(PERIOD_SALES),
        cash_text: naira(PERIOD_CASH),
        credit_text: naira(PERIOD_CREDIT),
        void_text: naira(PERIOD_VOID_AMOUNT),
        collected: collected_percent(PERIOD_CASH, PERIOD_SALES),
        count_all: COUNT_ALL,
        count_paid: COUNT_PAID,
        count_part: COUNT_PART,
        count_unpaid: COUNT_UNPAID,
        count_void: COUNT_VOID,
    }
}

// ---------- sale detail ----------

// one event in the activity trail of a sale, dot is a tailwind colour class
pub struct SaleEvent {
    pub title: &'static str,
    pub time: &'static str,
    pub text: &'static str,
    pub dot: &'static str,
}

// the mock activity trail of sale TL-000124
fn sale_events() -> Vec<SaleEvent> {
    vec![
        SaleEvent { title: "Sale saved, ₦30,000 received", time: "15 May 2025, 14:48", text: "Entered by Chinedu Eze. Receipt created.", dot: "bg-primary-container" },
        SaleEvent { title: "Debt recorded, ₦15,000", time: "15 May 2025, 14:48", text: "Added to Ngozi Eze's account. Due 29 May 2025.", dot: "bg-warning" },
        SaleEvent { title: "Stock reduced, 1 can", time: "15 May 2025, 14:48", text: "Grand Pure Soya Oil (25L) went from 39 to 38.", dot: "bg-info" },
        SaleEvent { title: "Receipt shared on WhatsApp", time: "15 May 2025, 14:49", text: "Link sent to +234 802 345 6789.", dot: "bg-success" },
    ]
}

#[derive(Template)]
#[template(path = "sales/detail.html")]
pub struct DetailPage {
    pub active: &'static str,
    pub number: &'static str,
    pub date_text: &'static str,
    pub cashier: &'static str,
    pub customer: &'static str,
    pub customer_initials: &'static str,
    pub customer_phone: &'static str,
    pub due_text: &'static str,
    pub note: &'static str,
    pub lines: Vec<ReceiptLine>,
    pub line_count: usize,
    pub total_text: String,
    pub paid_text: String,
    pub balance_text: String,
    pub owed_now_text: String,
    pub events: Vec<SaleEvent>,
    pub can_void: bool,
    pub whatsapp_link: &'static str,
}

// one sale in full, with its payments and activity
pub async fn detail_page() -> DetailPage {
    let lines = receipt_lines();
    let line_count = lines.len();
    let total = receipt_total(&lines);
    let balance = total - PAID_AMOUNT;

    DetailPage {
        active: "sales",
        number: "TL-000124",
        date_text: "15 May 2025, 14:48",
        cashier: "Chinedu Eze",
        customer: "Ngozi Eze",
        customer_initials: "NE",
        customer_phone: "+234 802 345 6789",
        due_text: "29 May 2025",
        note: "Customer will transfer the balance after delivery.",
        lines,
        line_count,
        total_text: naira(total),
        paid_text: naira(PAID_AMOUNT),
        balance_text: naira(balance),
        owed_now_text: naira(PREVIOUS_DEBT + balance),
        events: sale_events(),
        can_void: true,
        whatsapp_link: "https://wa.me/2348023456789?text=Hello%20Ngozi%2C%20here%20is%20your%20receipt%20TL-000124",
    }
}

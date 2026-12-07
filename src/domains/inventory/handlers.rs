use crate::domains::format::naira;
use askama_axum::Template;

// ---------- stock ----------

// one product in the stock list, qty can go below zero when sales run ahead of intake
pub struct StockRow {
    pub name: &'static str,
    pub sku: &'static str,
    pub category: &'static str,
    pub icon: &'static str,
    pub unit: &'static str,
    pub qty: i32,
    pub reorder_min: u32,
    pub warehouse: &'static str,
    pub spot: &'static str,
    pub last_when: &'static str,
    pub last_note: &'static str,
}

impl StockRow {
    // the stock state is ok, low, out or negative
    pub fn state(&self) -> &'static str {
        if self.qty < 0 {
            return "negative";
        }
        if self.qty == 0 {
            return "out";
        }
        if (self.qty as u32) < self.reorder_min {
            return "low";
        }

        "ok"
    }

    // the quantity written with its unit, for example 48 Bags
    pub fn qty_text(&self) -> String {
        format!("{} {}", self.qty, self.unit)
    }

    // the reorder level written for the table, for example Min 10 Bags
    pub fn min_text(&self) -> String {
        format!("Min {} {}", self.reorder_min, self.unit)
    }

    // the words inside the status chip
    pub fn status_text(&self) -> String {
        match self.state() {
            "negative" => format!("Negative ({}) • Flagged", self.qty),
            "out" => format!("0 {} out", self.unit),
            "low" => format!("Low stock • {}", self.qty_text()),
            _ => format!("OK • {}", self.qty_text()),
        }
    }

    // how full the little stock bar is, from 0 to 100
    pub fn fill_percent(&self) -> u32 {
        if self.qty <= 0 || self.reorder_min == 0 {
            return 0;
        }

        (self.qty as u32 * 100 / (self.reorder_min * 4)).min(100)
    }
}

// the mock stock shown in the list
fn mock_stock() -> Vec<StockRow> {
    vec![
        StockRow { name: "Mama Gold Pure Rice 50kg", sku: "PRD-001", category: "Grains & Flours", icon: "", unit: "Bags", qty: 48, reorder_min: 10, warehouse: "Yaba Main Warehouse", spot: "Aisle 2 • Shelf A2", last_when: "Today, 11:30 AM", last_note: "POS Sale #4021" },
        StockRow { name: "Grand Pure Soya Oil (25L)", sku: "PRD-008", category: "Edible Oils", icon: "", unit: "Cans", qty: 6, reorder_min: 15, warehouse: "Yaba Main Warehouse", spot: "Cold Rack 1", last_when: "Yesterday, 04:15 PM", last_note: "POS Sale #3988" },
        StockRow { name: "Golden Penny Semovita (10kg x 5)", sku: "PRD-014", category: "Grains & Flours", icon: "", unit: "Packs", qty: 0, reorder_min: 8, warehouse: "Yaba Main Warehouse", spot: "Bay 3 • Pallet #12", last_when: "2 days ago", last_note: "Dispatched order #1089" },
        StockRow { name: "Peak Milk Evaporated (160g Carton)", sku: "PRD-031", category: "Dairy & Provisions", icon: "", unit: "Cartons", qty: -2, reorder_min: 12, warehouse: "Sabo Retail Floor", spot: "Unrecorded supplier intake", last_when: "Today, 09:12 AM", last_note: "POS Direct Sale #4018" },
        StockRow { name: "Dangote Sugar Refined 50kg", sku: "PRD-022", category: "Packaged Foods", icon: "", unit: "Bags", qty: 115, reorder_min: 20, warehouse: "Yaba Main Warehouse", spot: "Bay 4 • Bulk Depot", last_when: "Oct 24, 02:40 PM", last_note: "GRN #094 Delivery" },
        StockRow { name: "Gino Tomato Paste (70g x 50)", sku: "PRD-045", category: "Condiments & Spices", icon: "", unit: "Cartons", qty: 4, reorder_min: 10, warehouse: "Yaba Main Warehouse", spot: "Section C • Rack 2", last_when: "Today, 10:05 AM", last_note: "Sale #4019" },
        StockRow { name: "Honeywell Wheat Flour (50kg)", sku: "PRD-019", category: "Grains & Flours", icon: "", unit: "Bags", qty: 32, reorder_min: 10, warehouse: "Yaba Main Warehouse", spot: "Bay 2", last_when: "Yesterday, 02:15 PM", last_note: "Stock Transfer In" },
    ]
}

// the numbers in the three cards at the top of the stock page
pub struct StockSummary {
    pub tracked: u32,
    pub services: u32,
    pub total_items: u32,
    pub valuation: u32,
    pub low: u32,
    pub out: u32,
    pub negative: u32,
    pub healthy: u32,
}

impl StockSummary {
    // the share of the catalogue that is tracked, for example 75.7%
    pub fn coverage_text(&self) -> String {
        format!("{:.1}%", self.tracked as f64 * 100.0 / self.total_items as f64)
    }

    // the tracked share as a whole number, for the bar width
    pub fn coverage_width(&self) -> u32 {
        self.tracked * 100 / self.total_items
    }

    // how wide a bar is for a count out of the tracked items, never thinner than 3
    pub fn share(&self, count: &u32) -> u32 {
        (*count * 100 / self.tracked).max(3)
    }

    // the stock valuation in naira
    pub fn valuation_text(&self) -> String {
        naira(self.valuation)
    }
}

// the mock numbers for the top cards
fn mock_summary() -> StockSummary {
    StockSummary { tracked: 112, services: 36, total_items: 148, valuation: 14850000, low: 8, out: 3, negative: 1, healthy: 101 }
}

// the stock list page
#[derive(Template)]
#[template(path = "inventory/index.html")]
pub struct StockTemplate {
    pub active: &'static str,
    pub summary: StockSummary,
    pub rows: Vec<StockRow>,
}

// shows the stock list
pub async fn stock_page() -> StockTemplate {
    StockTemplate {
        active: "inventory",
        summary: mock_summary(),
        rows: mock_stock(),
    }
}

// ---------- movements ----------

// writes a number with its sign, for example +340 or −8
fn signed(value: i32) -> String {
    if value < 0 {
        return format!("−{}", value.unsigned_abs());
    }

    format!("+{}", value)
}

// one line of the stock ledger, kind is sale, purchase, adjustment, void or opening
pub struct MovementRow {
    pub date: &'static str,
    pub time: &'static str,
    pub item: &'static str,
    pub sku: &'static str,
    pub category: &'static str,
    pub kind: &'static str,
    pub unit: &'static str,
    pub change: i32,
    pub balance: u32,
    pub actor: &'static str,
    pub role: &'static str,
    pub initials: &'static str,
    pub reference: &'static str,
    pub source_note: &'static str,
    pub audit_id: &'static str,
    pub origin: &'static str,
    pub audit_note: &'static str,
}

impl MovementRow {
    // the words inside the type chip
    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            "sale" => "Sale",
            "purchase" => "Purchase",
            "adjustment" => "Adjustment",
            "void" => "Void restore",
            _ => "Opening",
        }
    }

    // the icon inside the type chip
    pub fn kind_icon(&self) -> &'static str {
        match self.kind {
            "sale" => "shopping_cart",
            "purchase" => "local_shipping",
            "adjustment" => "tune",
            "void" => "undo",
            _ => "flag",
        }
    }

    // the change written with its sign and unit, for example −3 Bags
    pub fn change_text(&self) -> String {
        format!("{} {}", signed(self.change), self.unit)
    }

    // the balance after the movement, for example 48 Bags
    pub fn balance_text(&self) -> String {
        format!("{} {}", self.balance, self.unit)
    }

    // the balance before the movement, or a note for the opening stock
    pub fn prev_text(&self) -> String {
        if self.kind == "opening" {
            return "Initial baseline".to_string();
        }

        format!("Prev: {}", self.balance as i32 - self.change)
    }

    // the date and time together, for the detail popup
    pub fn when_text(&self) -> String {
        format!("{}, {}", self.date, self.time)
    }
}

// the mock ledger shown on the movements page
fn mock_movements() -> Vec<MovementRow> {
    vec![
        MovementRow { date: "15 May 2025", time: "14:32:08 WAT", item: "Mama Gold Pure Rice 50kg", sku: "PRD-001", category: "Grains & Flour", kind: "sale", unit: "Bags", change: -3, balance: 48, actor: "Chinedu Eze", role: "Cashier #2", initials: "CE", reference: "TL-REC-8921", source_note: "POS Terminal sale to customer Walk-in Buyer. Paid via POS Terminal #4.", audit_id: "AUD-99120", origin: "IP: 192.168.1.104 • POS Lane 2", audit_note: "Normal retail checkout transaction. Authenticated via Cashier session." },
        MovementRow { date: "15 May 2025", time: "13:15:44 WAT", item: "Grand Pure Soya Oil (25L)", sku: "PRD-008", category: "Cooking Oils", kind: "purchase", unit: "Cans", change: 50, balance: 64, actor: "Blessing Okon", role: "Storekeeper", initials: "BO", reference: "WB-LAG-9812-IN", source_note: "Supplier: Olam Nigeria Ltd. Goods received in pristine condition. Physical count matches invoice.", audit_id: "AUD-99104", origin: "IP: 192.168.1.140 • Warehouse Handheld", audit_note: "Intake confirmed against vendor manifest with batch verification #BN-2025-05." },
        MovementRow { date: "15 May 2025", time: "11:45:10 WAT", item: "Dangote Sugar Refined 50kg", sku: "PRD-022", category: "Sugar & Sweeteners", kind: "adjustment", unit: "Bags", change: -2, balance: 115, actor: "Adaeze Obi", role: "Owner (Supervisor PIN)", initials: "AO", reference: "ADJ-2025-042", source_note: "Manual damage write-off authorized by Adaeze Obi. Two bags torn during forklift unloading in Bay 3. Contents compromised.", audit_id: "AUD-99081", origin: "IP: 192.168.1.10 • Admin Desktop", audit_note: "Stock deduction due to warehouse water leakage incident. Bag contents non-salvageable." },
        MovementRow { date: "15 May 2025", time: "10:18:22 WAT", item: "Peak Milk Evaporated 160g", sku: "PRD-031", category: "Dairy", kind: "void", unit: "Cartons", change: 2, balance: 38, actor: "Chinedu Eze", role: "Cashier #2", initials: "CE", reference: "INV-0842-VOID", source_note: "Customer declined POS card terminal swipe after item scan. Cashier cancelled invoice #INV-0842 and returned items to shelf.", audit_id: "AUD-99042", origin: "IP: 192.168.1.104 • POS Lane 2", audit_note: "Auto-restocked to shelf stock after customer card declined 3x." },
        MovementRow { date: "15 May 2025", time: "09:50:31 WAT", item: "Golden Penny Semovita (10kg x 5)", sku: "PRD-014", category: "Flour & Pasta", kind: "sale", unit: "Bundles", change: -15, balance: 72, actor: "Tunde Bakare", role: "Wholesale Rep", initials: "TB", reference: "WS-9912", source_note: "Wholesale dispatcher fulfillment for Mama K Caterers. Cash on delivery cleared.", audit_id: "AUD-99015", origin: "IP: 192.168.1.112 • Sales iPad", audit_note: "Bulk wholesale clearance dispatched via Truck Driver Samuel (Plate: KJA-412-XA)." },
        MovementRow { date: "15 May 2025", time: "07:00:00 WAT", item: "Indomie Instant Noodles (Super Pack 40x)", sku: "PRD-044", category: "Packaged Foods", kind: "opening", unit: "Cartons", change: 120, balance: 120, actor: "System Migration", role: "TradeLogs Engine", initials: "SM", reference: "INIT-STORE-001", source_note: "Store warehouse inventory onboarding baseline. Initial count verified by Store Manager.", audit_id: "AUD-98920", origin: "Server: tl-edge-lagos-01", audit_note: "Baseline stock count imported from legacy Excel ledger." },
    ]
}

// the numbers in the four cards and the filter chips on the movements page
pub struct MovementSummary {
    pub logs: u32,
    pub net_units: i32,
    pub net_skus: u32,
    pub out_units: u32,
    pub out_value: u32,
    pub in_units: u32,
    pub waybills: u32,
    pub events: u32,
    pub variance: i32,
    pub sales: u32,
    pub purchases: u32,
    pub adjustments: u32,
    pub openings: u32,
    pub voids: u32,
}

impl MovementSummary {
    // the net change today, for example +340 units (28 SKUs)
    pub fn net_text(&self) -> String {
        format!("{} units ({} SKUs)", signed(self.net_units), self.net_skus)
    }

    // the units that left, for example −128 units
    pub fn out_text(&self) -> String {
        format!("−{} units", self.out_units)
    }

    // the value of the units that left, for example −₦1,420,000
    pub fn out_value_text(&self) -> String {
        format!("−{}", naira(self.out_value))
    }

    // the units that came in, for example +460 units
    pub fn in_text(&self) -> String {
        format!("+{} units", self.in_units)
    }

    // the net difference from recounts, for example Net −8 units
    pub fn variance_text(&self) -> String {
        format!("Net {} units", signed(self.variance))
    }
}

// the mock numbers for the movements page
fn mock_movement_summary() -> MovementSummary {
    MovementSummary { logs: 86, net_units: 340, net_skus: 28, out_units: 128, out_value: 1420000, in_units: 460, waybills: 3, events: 4, variance: -8, sales: 54, purchases: 18, adjustments: 7, openings: 4, voids: 3 }
}

// the stock movements page
#[derive(Template)]
#[template(path = "inventory/movements.html")]
pub struct MovementsTemplate {
    pub active: &'static str,
    pub summary: MovementSummary,
    pub rows: Vec<MovementRow>,
}

// shows the stock movements ledger
pub async fn movements_page() -> MovementsTemplate {
    MovementsTemplate {
        active: "inventory",
        summary: mock_movement_summary(),
        rows: mock_movements(),
    }
}

// ---------- add stock and adjust ----------

// one product picked for adding stock or adjusting it
pub struct PickedItem {
    pub name: &'static str,
    pub sku: &'static str,
    pub category: &'static str,
    pub icon: &'static str,
    pub unit: &'static str,
    pub on_hand: u32,
    pub cost: u32,
    pub price: u32,
    pub spot: &'static str,
}

impl PickedItem {
    // the stock on hand with its unit, for example 14 Bags
    pub fn on_hand_text(&self) -> String {
        format!("{} {}", self.on_hand, self.unit)
    }

    // the cost price in naira
    pub fn cost_text(&self) -> String {
        naira(self.cost)
    }

    // the selling price in naira
    pub fn price_text(&self) -> String {
        naira(self.price)
    }
}

// the mock item shown in the add stock tab
fn mock_add_item() -> PickedItem {
    PickedItem { name: "Mama Gold Pure Rice 50kg", sku: "PRD-001", category: "Grains & Flours", icon: "grain", unit: "Bags", on_hand: 14, cost: 61500, price: 68000, spot: "Yaba Main Warehouse" }
}

// the mock item shown in the adjust stock tab
fn mock_adjust_item() -> PickedItem {
    PickedItem { name: "Grand Pure Soya Oil (25L)", sku: "OIL-089", category: "Edible Oils", icon: "oil_barrel", unit: "Cans", on_hand: 26, cost: 42000, price: 48000, spot: "Warehouse Yaba Slot C-4" }
}

// one line in the recent operations list, kind is add or remove
pub struct RecentOp {
    pub title: &'static str,
    pub note: &'static str,
    pub who: &'static str,
    pub when: &'static str,
    pub kind: &'static str,
    pub verified: bool,
}

// the mock recent operations
fn mock_recent() -> Vec<RecentOp> {
    vec![
        RecentOp { title: "+50 Cans Grand Soya Oil", note: "Purchase • WB-9812-IN", who: "Blessing Okon (Storekeeper)", when: "10m ago", kind: "add", verified: false },
        RecentOp { title: "-2 Bags Dangote Sugar", note: "Adjustment: Damaged", who: "Adaeze Obi (PIN verified)", when: "1h ago", kind: "remove", verified: true },
        RecentOp { title: "+12 Cartons Indomie Super", note: "Restock intake • WB-9804", who: "Blessing Okon (Storekeeper)", when: "3h ago", kind: "add", verified: false },
    ]
}

// the depot card on the side of the adjust page
pub struct DepotSnapshot {
    pub name: &'static str,
    pub capacity: u32,
    pub valuation: u32,
    pub sku_lines: u32,
}

impl DepotSnapshot {
    // the total stock valuation in naira
    pub fn valuation_text(&self) -> String {
        naira(self.valuation)
    }
}

// the mock depot numbers
fn mock_depot() -> DepotSnapshot {
    DepotSnapshot { name: "Yaba Central Warehouse", capacity: 92, valuation: 38420500, sku_lines: 148 }
}

// the suppliers in the add stock dropdown
fn supplier_names() -> Vec<&'static str> {
    vec![
        "Dangote Agro Mills Ltd",
        "Flour Mills of Nigeria Plc",
        "Golden Penny Food Distribution",
        "Direct Farm Intake (Kano Grain Exchange)",
    ]
}

// the reasons in the adjust stock dropdown
fn reason_names() -> Vec<&'static str> {
    vec![
        "Damaged or leaking (discarded)",
        "Expired goods",
        "Lost, pilferage or shrinkage",
        "Physical inventory recount correction",
        "Supplier over-delivery or bonus",
        "Other operational adjustment",
    ]
}

// the add stock or adjust page
#[derive(Template)]
#[template(path = "inventory/adjust.html")]
pub struct AdjustTemplate {
    pub active: &'static str,
    pub add_item: PickedItem,
    pub adjust_item: PickedItem,
    pub suppliers: Vec<&'static str>,
    pub reasons: Vec<&'static str>,
    pub recent: Vec<RecentOp>,
    pub depot: DepotSnapshot,
}

// shows the add stock or adjust page
pub async fn adjust_page() -> AdjustTemplate {
    AdjustTemplate {
        active: "inventory",
        add_item: mock_add_item(),
        adjust_item: mock_adjust_item(),
        suppliers: supplier_names(),
        reasons: reason_names(),
        recent: mock_recent(),
        depot: mock_depot(),
    }
}

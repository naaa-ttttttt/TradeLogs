use askama_axum::Template;

use crate::domains::format::{
    chip_classes, dot_class, money_status_label, money_status_tone, naira, percent_text, text_class,
};

// the period figures in whole naira, every card and page is worked out from these
const SALES: u32 = 4_850_000;
const REVENUE: u32 = 4_620_000;
const CASH_RECEIVED: u32 = 3_920_000;
const COST_OF_GOODS: u32 = 2_810_000;
const EXPENSES: u32 = 640_000;
const OTHER_INCOME: u32 = 95_000;
const MONEY_OUT: u32 = 3_450_000;

// ---------- financial overview ----------

// one choice in the period menu
pub struct PeriodOption {
    pub label: &'static str,
    pub current: bool,
}

// one figure card, value_tone colours the number and badge_tone colours the small pill
pub struct Metric {
    pub label: &'static str,
    pub tip: &'static str,
    pub value: String,
    pub value_tone: &'static str,
    pub badge: String,
    pub badge_tone: &'static str,
    pub note: &'static str,
    pub highlight: bool,
    pub warning: &'static str,
}

impl Metric {
    // the colour of the big number
    pub fn value_class(&self) -> &'static str {
        text_class(self.value_tone)
    }

    // the colours of the small pill
    pub fn badge_class(&self) -> &'static str {
        chip_classes(self.badge_tone)
    }
}

// one place where money is kept, like the till or a bank account
pub struct AccountBalance {
    pub name: &'static str,
    pub detail: &'static str,
    pub icon: &'static str,
    pub balance: u32,
}

impl AccountBalance {
    pub fn balance_text(&self) -> String {
        naira(self.balance)
    }
}

// one line in the money in and money out ledger, flow is in or out, status is cleared, pending or reversed
pub struct LedgerEntry {
    pub date: &'static str,
    pub time: &'static str,
    pub reference: &'static str,
    pub title: &'static str,
    pub note: &'static str,
    pub flow: &'static str,
    pub source_icon: &'static str,
    pub source: &'static str,
    pub account: &'static str,
    pub account_tone: &'static str,
    pub amount: u32,
    pub status: &'static str,
}

impl LedgerEntry {
    // true when money came in
    pub fn is_in(&self) -> bool {
        self.flow == "in"
    }

    // the amount with a plus or minus sign
    pub fn amount_text(&self) -> String {
        let sign = if self.is_in() { "+" } else { "-" };

        format!("{}{}", sign, naira(self.amount))
    }

    // green for money in, red for money out
    pub fn amount_class(&self) -> &'static str {
        if self.is_in() { "text-success" } else { "text-error" }
    }

    pub fn status_label(&self) -> &'static str {
        money_status_label(self.status)
    }

    pub fn status_class(&self) -> &'static str {
        chip_classes(money_status_tone(self.status))
    }

    // the dot in front of the account name
    pub fn account_dot(&self) -> &'static str {
        dot_class(self.account_tone)
    }
}

#[derive(Template)]
#[template(path = "finance/index.html")]
pub struct FinancePage {
    pub active: &'static str,
    pub period: &'static str,
    pub periods: Vec<PeriodOption>,
    pub metrics: Vec<Metric>,
    pub money_in: String,
    pub money_out: String,
    pub net_inflow: String,
    pub out_percent: u32,
    pub accounts: Vec<AccountBalance>,
    pub entries: Vec<LedgerEntry>,
    pub entry_total: u32,
}

// the choices in the period menu
fn build_periods() -> Vec<PeriodOption> {
    let today = PeriodOption { label: "Today", current: false };
    let week = PeriodOption { label: "This week", current: false };
    let month = PeriodOption { label: "This month (December 2026)", current: false };
    let last_month = PeriodOption { label: "Last month (November 2026)", current: true };
    let quarter = PeriodOption { label: "This quarter (Q4 2026)", current: false };
    let custom = PeriodOption { label: "Custom range", current: false };

    vec![today, week, month, last_month, quarter, custom]
}

// makes one figure card without a warning
fn metric(
    label: &'static str,
    tip: &'static str,
    value: u32,
    value_tone: &'static str,
    badge: String,
    badge_tone: &'static str,
    note: &'static str,
) -> Metric {
    Metric { label, tip, value: naira(value), value_tone, badge, badge_tone, note, highlight: false, warning: "" }
}

// the eight figure cards, each one follows the finance definitions in the PRD
fn build_metrics() -> Vec<Metric> {
    let receivables = SALES - CASH_RECEIVED;
    let gross_profit = REVENUE - COST_OF_GOODS;
    let net_profit = gross_profit + OTHER_INCOME - EXPENSES;

    let sales = metric("Sales", "Value sold before discounts, counted on the sale date.", SALES, "text", "+8.4%".to_string(), "success", "vs last month");
    let revenue = metric("Revenue", "Sales minus discounts and returns.", REVENUE, "text", "+7.1%".to_string(), "success", "after discounts and returns");
    let cash = metric("Cash received", "Money that actually came in, counted on the payment date.", CASH_RECEIVED, "success", format!("{} of revenue", percent_text(CASH_RECEIVED, REVENUE)), "success", "paid in");
    let owed = metric("Receivables", "What customers still owe.", receivables, "warning", "Needs collection".to_string(), "warning", "18 customers owe money");
    let cost = metric("Cost of goods sold", "Quantity sold times the cost kept on the sale line at sale time.", COST_OF_GOODS, "text", format!("{} of revenue", percent_text(COST_OF_GOODS, REVENUE)), "neutral", "cost at sale time");
    let spent = metric("Expenses", "Running costs, staff cost and stock write-offs. Stock purchases are not expenses.", EXPENSES, "error", "14 vouchers".to_string(), "error", "including diesel and rent");
    let other = metric("Other income", "Income that does not come from selling.", OTHER_INCOME, "text", "+12.0%".to_string(), "success", "storage fees and scrap");

    let profit_base = metric("Estimated net profit", "Gross profit plus other income minus expenses.", net_profit, "text", format!("{} net margin", percent_text(net_profit, SALES)), "primary", "before tax");
    let profit = Metric { highlight: true, warning: "Missing cost info for 3 items, so cost of goods sold is an estimate.", ..profit_base };

    vec![sales, revenue, cash, owed, cost, spent, other, profit]
}

// the places money is kept
fn build_accounts() -> Vec<AccountBalance> {
    let till = AccountBalance { name: "Main cash till", detail: "Drawer 01", icon: "point_of_sale", balance: 342_500 };
    let bank = AccountBalance { name: "First Bank Business", detail: "Account ••9021", icon: "account_balance", balance: 2_880_450 };
    let pos = AccountBalance { name: "Moniepoint POS", detail: "Terminal MP-448", icon: "contactless", balance: 697_050 };

    vec![till, bank, pos]
}

// six recent lines of the ledger
fn build_entries() -> Vec<LedgerEntry> {
    let sale = LedgerEntry { date: "30 Nov 2026", time: "02:48 PM", reference: "TXN-8821", title: "Cash sale: soya oil", note: "Walk-in customer, sale INV-9190", flow: "in", source_icon: "receipt_long", source: "Sale INV-9190", account: "Moniepoint POS", account_tone: "success", amount: 30_000, status: "cleared" };
    let repayment = LedgerEntry { date: "30 Nov 2026", time: "11:15 AM", reference: "TXN-8819", title: "Debt repayment: Ngozi Eze", note: "Part payment on a credit sale", flow: "in", source_icon: "payments", source: "Repayment RP-0412", account: "First Bank Business", account_tone: "info", amount: 75_000, status: "cleared" };
    let diesel = LedgerEntry { date: "29 Nov 2026", time: "04:30 PM", reference: "TXN-8814", title: "Generator diesel: Oando Yaba", note: "30 litres at ₦1,150 a litre", flow: "out", source_icon: "description", source: "Voucher EXP-094", account: "Main cash till", account_tone: "warning", amount: 34_500, status: "cleared" };
    let stock = LedgerEntry { date: "29 Nov 2026", time: "10:05 AM", reference: "TXN-8802", title: "Stock purchase: flour", note: "50 bags from the flour distributor", flow: "out", source_icon: "inventory_2", source: "Supplier PO-1049", account: "First Bank Business", account_tone: "info", amount: 1_850_000, status: "cleared" };
    let courier = LedgerEntry { date: "28 Nov 2026", time: "03:20 PM", reference: "TXN-8798", title: "Courier: same-day waybill", note: "Carton sent to a customer in Ikeja", flow: "out", source_icon: "local_shipping", source: "Voucher EXP-091", account: "Main cash till", account_tone: "warning", amount: 12_500, status: "pending" };
    let storage = LedgerEntry { date: "27 Nov 2026", time: "09:40 AM", reference: "TXN-8785", title: "Other income: storage fee", note: "Overnight cold room space for Bisi Bakes", flow: "in", source_icon: "article", source: "Receipt INC-018", account: "Moniepoint POS", account_tone: "success", amount: 25_000, status: "cleared" };

    vec![sale, repayment, diesel, stock, courier, storage]
}

// shows the financial overview
pub async fn finance_page() -> FinancePage {
    let money_in = CASH_RECEIVED + OTHER_INCOME;
    let net_inflow = money_in - MONEY_OUT;
    let out_percent = MONEY_OUT * 100 / money_in;

    FinancePage {
        active: "finance",
        period: "Last month (November 2026)",
        periods: build_periods(),
        metrics: build_metrics(),
        money_in: naira(money_in),
        money_out: naira(MONEY_OUT),
        net_inflow: naira(net_inflow),
        out_percent,
        accounts: build_accounts(),
        entries: build_entries(),
        entry_total: 48,
    }
}

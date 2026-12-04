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

// ---------- expenses and other income ----------

// one expense voucher, status is cleared, pending or reversed
pub struct ExpenseRow {
    pub voucher: &'static str,
    pub by: &'static str,
    pub date: &'static str,
    pub time: &'static str,
    pub category: &'static str,
    pub category_tone: &'static str,
    pub title: &'static str,
    pub detail_icon: &'static str,
    pub detail: &'static str,
    pub method_icon: &'static str,
    pub method: &'static str,
    pub amount: u32,
    pub status: &'static str,
    pub reversal_note: &'static str,
}

impl ExpenseRow {
    // the amount without a sign
    pub fn plain_amount(&self) -> String {
        naira(self.amount)
    }

    // money going out, so the amount has a minus sign
    pub fn amount_text(&self) -> String {
        format!("-{}", naira(self.amount))
    }

    pub fn category_class(&self) -> &'static str {
        chip_classes(self.category_tone)
    }

    pub fn category_dot(&self) -> &'static str {
        dot_class(self.category_tone)
    }

    pub fn status_label(&self) -> &'static str {
        money_status_label(self.status)
    }

    pub fn status_class(&self) -> &'static str {
        chip_classes(money_status_tone(self.status))
    }

    // only cleared vouchers can be reversed
    pub fn is_cleared(&self) -> bool {
        self.status == "cleared"
    }

    pub fn is_reversed(&self) -> bool {
        self.status == "reversed"
    }
}

// one entry of other income, money that does not come from selling
pub struct IncomeRow {
    pub reference: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub date: &'static str,
    pub amount: u32,
    pub icon: &'static str,
}

impl IncomeRow {
    pub fn amount_text(&self) -> String {
        format!("+{}", naira(self.amount))
    }
}

// one expense category with its colour
pub struct CategoryRow {
    pub name: &'static str,
    pub tone: &'static str,
}

impl CategoryRow {
    pub fn dot(&self) -> &'static str {
        dot_class(self.tone)
    }
}

// one rule on the categories and rules tab
pub struct RuleRow {
    pub title: &'static str,
    pub note: &'static str,
    pub value: &'static str,
    pub strict: bool,
}

#[derive(Template)]
#[template(path = "finance/expenses.html")]
pub struct ExpensesPage {
    pub active: &'static str,
    pub period: &'static str,
    pub total_expenses: String,
    pub voucher_count: u32,
    pub pending_count: u32,
    pub cleared_count: u32,
    pub reversed_count: u32,
    pub income_total: String,
    pub income_count: usize,
    pub net_impact: String,
    pub expenses: Vec<ExpenseRow>,
    pub incomes: Vec<IncomeRow>,
    pub categories: Vec<CategoryRow>,
    pub income_sources: Vec<&'static str>,
    pub accounts: Vec<AccountBalance>,
    pub rules: Vec<RuleRow>,
    pub next_voucher: &'static str,
    pub recorded_by: &'static str,
}

// five recent expense vouchers
fn build_expenses() -> Vec<ExpenseRow> {
    let diesel = ExpenseRow { voucher: "EXP-094", by: "Chinedu E.", date: "30 Nov 2026", time: "11:20 AM", category: "Facility and diesel", category_tone: "warning", title: "Generator diesel, 30 litres at ₦1,150 a litre", detail_icon: "storefront", detail: "Supplier: Oando Yaba", method_icon: "point_of_sale", method: "Main cash till", amount: 34_500, status: "cleared", reversal_note: "" };
    let transport = ExpenseRow { voucher: "EXP-093", by: "Adaeze O.", date: "29 Nov 2026", time: "04:15 PM", category: "Transport and logistics", category_tone: "primary", title: "Staff transport and dispatch fuel", detail_icon: "directions_bus", detail: "Logistics team daily dispatch", method_icon: "account_balance", method: "First Bank transfer", amount: 12_500, status: "cleared", reversal_note: "" };
    let packaging = ExpenseRow { voucher: "EXP-092", by: "Chinedu E.", date: "28 Nov 2026", time: "09:40 AM", category: "Packaging and supplies", category_tone: "info", title: "Packaging: 500 carton boxes and tape", detail_icon: "inventory_2", detail: "Supplier: BoxCraft Nig Ltd", method_icon: "credit_card", method: "Moniepoint POS", amount: 85_000, status: "pending", reversal_note: "" };
    let power = ExpenseRow { voucher: "EXP-091", by: "Adaeze O.", date: "27 Nov 2026", time: "02:00 PM", category: "Utilities and power", category_tone: "success", title: "Shop electricity token", detail_icon: "bolt", detail: "Prepaid meter, Yaba shop", method_icon: "payments", method: "Petty cash box", amount: 18_000, status: "cleared", reversal_note: "" };
    let cleaning = ExpenseRow { voucher: "EXP-088", by: "Chinedu E.", date: "25 Nov 2026", time: "08:50 AM", category: "Sundry and other", category_tone: "neutral", title: "Cleaning detergent and mop packs", detail_icon: "history", detail: "", method_icon: "point_of_sale", method: "Main cash till", amount: 6_800, status: "reversed", reversal_note: "Reversed by Adaeze Obi. Reason: duplicate voucher entry." };

    vec![diesel, transport, packaging, power, cleaning]
}

// the other income entries for the period
fn build_incomes() -> Vec<IncomeRow> {
    let storage = IncomeRow { reference: "INC-014", title: "Storage space fee", detail: "Payer: Bisi Bakes. Paid into First Bank Business.", date: "14 Nov 2026", amount: 25_000, icon: "warehouse" };
    let cartons = IncomeRow { reference: "INC-013", title: "Empty cartons and paper sold", detail: "Buyer: Shomolu Recyclers. Paid into the main cash till.", date: "11 Nov 2026", amount: 15_000, icon: "recycling" };
    let delivery = IncomeRow { reference: "INC-012", title: "Delivery charge recovered", detail: "Courier refund. Paid into Moniepoint POS.", date: "8 Nov 2026", amount: 55_000, icon: "local_shipping" };

    vec![storage, cartons, delivery]
}

// the expense categories
fn build_categories() -> Vec<CategoryRow> {
    let diesel = CategoryRow { name: "Facility and diesel", tone: "warning" };
    let power = CategoryRow { name: "Utilities and power", tone: "success" };
    let transport = CategoryRow { name: "Transport and logistics", tone: "primary" };
    let packaging = CategoryRow { name: "Packaging and supplies", tone: "info" };
    let rent = CategoryRow { name: "Rent and storage", tone: "neutral" };
    let sundry = CategoryRow { name: "Sundry and other", tone: "neutral" };

    vec![diesel, power, transport, packaging, rent, sundry]
}

// sample rules for the rules tab, the real limits are still an open question in the PRD
fn build_rules() -> Vec<RuleRow> {
    let petty = RuleRow { title: "Petty cash daily limit", note: "Vouchers below this can be paid by a cashier without a manager PIN.", value: "₦20,000", strict: false };
    let dual = RuleRow { title: "Second approval limit", note: "Vouchers above this need the Owner or a manager to confirm with a PIN.", value: "Above ₦50,000", strict: false };
    let reversal = RuleRow { title: "Reversals", note: "Every reversal needs a manager PIN and a written reason.", value: "Strict", strict: true };

    vec![petty, dual, reversal]
}

// shows expenses and other income
pub async fn expenses_page() -> ExpensesPage {
    let incomes = build_incomes();
    let income_total: u32 = incomes.iter().map(|income| income.amount).sum();
    let income_count = incomes.len();
    let sign = if income_total > EXPENSES { "+" } else { "-" };
    let net_impact = format!("{}{}", sign, naira(EXPENSES.abs_diff(income_total)));

    ExpensesPage {
        active: "finance",
        period: "November 2026",
        total_expenses: naira(EXPENSES),
        voucher_count: 14,
        pending_count: 2,
        cleared_count: 11,
        reversed_count: 1,
        income_total: naira(income_total),
        income_count,
        net_impact,
        expenses: build_expenses(),
        incomes,
        categories: build_categories(),
        income_sources: vec!["Storage or space rent", "Scrap and carton sales", "Delivery charge recovered", "Supplier rebate", "Bank interest", "Other income"],
        accounts: build_accounts(),
        rules: build_rules(),
        next_voucher: "EXP-095",
        recorded_by: "Adaeze Obi (Owner)",
    }
}

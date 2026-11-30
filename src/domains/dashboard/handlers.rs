use askama_axum::Template;

// one gradient card at the top of the page
pub struct StatCard {
    pub label: &'static str,
    pub value: &'static str,
    pub change: &'static str,
    pub note: &'static str,
    pub icon: &'static str,
    pub tone: &'static str,
}

// one of the three cards that need attention
pub struct AttentionCard {
    pub label: &'static str,
    pub value: &'static str,
    pub badge: &'static str,
    pub footer: &'static str,
    pub link_text: &'static str,
    pub icon: &'static str,
    pub tone: &'static str,
}

// one day in the sales against cash chart
pub struct DayBar {
    pub day: &'static str,
    pub sales_percent: u8,
    pub cash_percent: u8,
    pub is_peak: bool,
    pub tooltip: &'static str,
}

// one slice of the category donut
pub struct CategorySlice {
    pub name: &'static str,
    pub percent: u8,
    pub amount: &'static str,
    pub colour: &'static str,
    pub dash: String,
    pub offset: String,
}

// one row in recent transactions
pub struct Transaction {
    pub reference: &'static str,
    pub customer: &'static str,
    pub when: &'static str,
    pub method: &'static str,
    pub method_icon: &'static str,
    pub amount: &'static str,
    pub status: &'static str,
}

// one line in recent activity
pub struct Activity {
    pub title: &'static str,
    pub time: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub tone: &'static str,
}

// everything the dashboard page needs
#[derive(Template)]
#[template(path = "dashboard/index.html")]
pub struct DashboardPage {
    pub active: &'static str,
    pub organisation_name: &'static str,
    pub user_name: &'static str,
    pub stats: Vec<StatCard>,
    pub attention: Vec<AttentionCard>,
    pub bars: Vec<DayBar>,
    pub collection_rate: &'static str,
    pub daily_average: &'static str,
    pub slices: Vec<CategorySlice>,
    pub total_units: &'static str,
    pub transactions: Vec<Transaction>,
    pub transaction_summary: &'static str,
    pub activity: Vec<Activity>,
}


// the four gradient cards: sales, cash received, expenses, net profit
fn build_stats() -> Vec<StatCard> {
    let sales = StatCard { label: "Total Sales", value: "₦1,250,000", change: "+14.2%", note: "vs last month", icon: "trending_up", tone: "blue" };
    let cash = StatCard { label: "Cash Received", value: "₦980,000", change: "+8.5%", note: "vs last month", icon: "receipt_long", tone: "sky" };
    let expenses = StatCard { label: "Expenses", value: "₦310,000", change: "-3.1%", note: "vs last month", icon: "account_balance_wallet", tone: "yellow" };
    let profit = StatCard { label: "Net Profit", value: "₦420,000", change: "+22.4%", note: "vs last month", icon: "analytics", tone: "navy" };

    vec![sales, cash, expenses, profit]
}

// the three cards that point at things to act on
fn build_attention() -> Vec<AttentionCard> {
    let debts = AttentionCard { label: "Outstanding Debts", value: "₦340,000", badge: "Action needed", footer: "12 customers owe money", link_text: "View overdue", icon: "pending_actions", tone: "error" };
    let stock = AttentionCard { label: "Stock Alert", value: "6 items out", badge: "Low stock", footer: "Check your stock levels", link_text: "View stock", icon: "inventory", tone: "accent" };
    let payroll = AttentionCard { label: "Next Payroll Due", value: "28 Dec 2026", badge: "In 28 days", footer: "18 staff · ₦2,450,000", link_text: "Review", icon: "event_repeat", tone: "info" };

    vec![debts, stock, payroll]
}

// seven days of sales and cash, as percentages of the chart height
fn build_bars() -> Vec<DayBar> {
    let mon = DayBar { day: "Mon", sales_percent: 48, cash_percent: 40, is_peak: false, tooltip: "" };
    let tue = DayBar { day: "Tue", sales_percent: 62, cash_percent: 55, is_peak: false, tooltip: "" };
    let wed = DayBar { day: "Wed", sales_percent: 75, cash_percent: 60, is_peak: false, tooltip: "" };
    let thu = DayBar { day: "Thu", sales_percent: 58, cash_percent: 52, is_peak: false, tooltip: "" };
    let fri = DayBar { day: "Fri", sales_percent: 88, cash_percent: 82, is_peak: true, tooltip: "Fri: ₦245k" };
    let sat = DayBar { day: "Sat", sales_percent: 70, cash_percent: 66, is_peak: false, tooltip: "" };
    let sun = DayBar { day: "Sun", sales_percent: 35, cash_percent: 30, is_peak: false, tooltip: "" };

    vec![mon, tue, wed, thu, fri, sat, sun]
}

// the donut slices, with the circle lengths worked out from each percentage
fn build_slices() -> Vec<CategorySlice> {
    // name, percent, amount and colour variable for each category
    let rows = [
        ("Clothing", 42u8, "₦525k", "rgb(var(--c-primary))"),
        ("Food and drinks", 26, "₦325k", "rgb(var(--c-info))"),
        ("Accessories", 18, "₦225k", "rgb(var(--c-accent))"),
        ("Services", 14, "₦175k", "rgb(var(--c-success))"),
    ];

    // the full length around a circle of radius 46
    let circumference = 2.0 * std::f64::consts::PI * 46.0;

    // how much of the circle earlier slices have already used
    let mut used = 0.0;
    let mut slices = Vec::new();

    for (name, percent, amount, colour) in rows {
        let length = circumference * f64::from(percent) / 100.0;
        let dash = format!("{:.1} {:.1}", length, circumference);
        let offset = format!("{:.1}", -used);

        let slice = CategorySlice { name, percent, amount, colour, dash, offset };
        slices.push(slice);

        used += length;
    }

    slices
}

// five recent sales and payments
fn build_transactions() -> Vec<Transaction> {
    let first = Transaction { reference: "#TR-8492", customer: "Amina Bello", when: "Today, 02:45 PM", method: "Transfer", method_icon: "swap_horiz", amount: "₦185,000", status: "Paid" };
    let second = Transaction { reference: "#TR-8491", customer: "Kalu Trading", when: "Today, 01:15 PM", method: "POS Card", method_icon: "credit_card", amount: "₦420,000", status: "Paid" };
    let third = Transaction { reference: "#TR-8490", customer: "Folake and Sons", when: "Today, 11:30 AM", method: "Cash", method_icon: "payments", amount: "₦75,500", status: "Pending" };
    let fourth = Transaction { reference: "#TR-8489", customer: "Horizon Logistics", when: "Yesterday, 04:10 PM", method: "Bank Deposit", method_icon: "account_balance", amount: "₦310,000", status: "Overdue" };
    let fifth = Transaction { reference: "#TR-8488", customer: "Chukwuma Stores", when: "Yesterday, 02:00 PM", method: "Transfer", method_icon: "swap_horiz", amount: "₦94,200", status: "Paid" };

    vec![first, second, third, fourth, fifth]
}

// five recent things that happened in the organisation
fn build_activity() -> Vec<Activity> {
    let payment = Activity { title: "Kalu Trading", time: "5m ago", text: "Paid ₦420,000 by transfer", icon: "price_check", tone: "success" };
    let low_stock = Activity { title: "Low stock", time: "22m ago", text: "A4 paper has 4 units left", icon: "warning", tone: "warning" };
    let new_sale = Activity { title: "New sale recorded", time: "1h ago", text: "Sale #TR-8492 entered by Adaeze Obi", icon: "post_add", tone: "primary" };
    let payroll = Activity { title: "Payroll draft", time: "3h ago", text: "December draft is waiting for review", icon: "lock_clock", tone: "neutral" };
    let stock_in = Activity { title: "Stock received", time: "5h ago", text: "50 units added from Prime Suppliers", icon: "local_shipping", tone: "info" };

    vec![payment, low_stock, new_sale, payroll, stock_in]
}

// the handler: gathers all the mock data into the page
pub async fn dashboard_page() -> DashboardPage {
    let page = DashboardPage {
        active: "dashboard",
        organisation_name: "Ade Stores",
        user_name: "Adaeze Obi",
        stats: build_stats(),
        attention: build_attention(),
        bars: build_bars(),
        collection_rate: "91.8%",
        daily_average: "₦178,500",
        slices: build_slices(),
        total_units: "1,840",
        transactions: build_transactions(),
        transaction_summary: "Showing 1 to 5 of 64 sales",
        activity: build_activity(),
    };

    page
}

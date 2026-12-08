use askama_axum::Template;

pub struct ReportCard {
    pub label: &'static str,
    pub value: &'static str,
    pub note: &'static str,
}

pub struct SaleLine {
    pub date: &'static str,
    pub receipt: &'static str,
    pub customer: &'static str,
    pub seller: &'static str,
    pub items: &'static str,
    pub method: &'static str,
    pub total: &'static str,
    pub balance: &'static str,
    pub status: &'static str,
}

fn mock_cards() -> Vec<ReportCard> {
    vec![
        ReportCard { label: "Sales", value: "₦4,850,000", note: "142 sales" },
        ReportCard { label: "Money owed to you", value: "₦340,000", note: "18 customers" },
        ReportCard { label: "Expenses", value: "₦1,620,000", note: "34 entries" },
        ReportCard { label: "Stock value", value: "₦8,450,000", note: "4 items low" },
        ReportCard { label: "Payroll", value: "₦1,240,000", note: "8 staff" },
        ReportCard { label: "Activity", value: "318", note: "2 voided sales" },
    ]
}

fn mock_sales() -> Vec<SaleLine> {
    vec![
        SaleLine { date: "28 Nov 2025", receipt: "#TL-000142", customer: "Ngozi Eze", seller: "Chinedu Okafor", items: "50 bags flour", method: "Transfer", total: "₦850,000", balance: "₦0", status: "Paid" },
        SaleLine { date: "28 Nov 2025", receipt: "#TL-000141", customer: "Babatunde Lawal", seller: "Chinedu Okafor", items: "20 cartons tomato paste", method: "POS", total: "₦320,000", balance: "₦0", status: "Paid" },
        SaleLine { date: "27 Nov 2025", receipt: "#TL-000140", customer: "Chidi Okafor", seller: "Adaeze Obi", items: "15 drums vegetable oil", method: "Cash and credit", total: "₦495,000", balance: "₦245,000", status: "Part paid" },
        SaleLine { date: "26 Nov 2025", receipt: "#TL-000137", customer: "Emeka Nnamdi", seller: "Chinedu Okafor", items: "12 cartons milk powder", method: "Credit", total: "₦185,000", balance: "₦185,000", status: "Unpaid" },
    ]
}

#[derive(Template)]
#[template(path = "reports/index.html")]
pub struct ReportsTemplate {
    pub active: &'static str,
    pub period: &'static str,
    pub cards: Vec<ReportCard>,
    pub sales: Vec<SaleLine>,
}

pub async fn reports_page() -> ReportsTemplate {
    ReportsTemplate {
        active: "reports",
        period: "1 to 30 November 2025",
        cards: mock_cards(),
        sales: mock_sales(),
    }
}

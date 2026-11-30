use askama_axum::Template;

// one request waiting for a decision
pub struct ApprovalItem {
    pub kind: &'static str,
    pub kind_label: &'static str,
    pub initials: &'static str,
    pub title: &'static str,
    pub requested_by: &'static str,
    pub requester_role: &'static str,
    pub when: &'static str,
    pub before: Option<&'static str>,
    pub after: Option<&'static str>,
    pub change: Option<&'static str>,
    pub note: &'static str,
    pub selected: bool,
    pub locked: bool,
}

// the side panel for the request being reviewed
pub struct ReviewPanel {
    pub person: &'static str,
    pub requester: &'static str,
    pub requester_initials: &'static str,
    pub requester_role: &'static str,
    pub when: &'static str,
    pub salary_before: &'static str,
    pub salary_after: &'static str,
    pub change_text: &'static str,
    pub title_before: &'static str,
    pub title_after: &'static str,
    pub justification: &'static str,
}

// the approvals inbox page
#[derive(Template)]
#[template(path = "approvals/index.html")]
pub struct ApprovalsPage {
    pub active: &'static str,
    pub items: Vec<ApprovalItem>,
    pub payroll_count: usize,
    pub expenses_count: usize,
    pub approved_today: u32,
    pub rejected_today: u32,
    pub review: ReviewPanel,
}

// the salary change that is open in the side panel
fn build_salary_item() -> ApprovalItem {
    ApprovalItem {
        kind: "payroll",
        kind_label: "Salary change",
        initials: "CE",
        title: "Salary change for Musa Bello",
        requested_by: "Chinedu Eze",
        requester_role: "Store manager",
        when: "Today, 08:30 AM",
        before: Some("₦80,000 / mo"),
        after: Some("₦100,000 / mo"),
        change: Some("+25.0%"),
        note: "Needs your PIN to approve.",
        selected: true,
        locked: false,
    } // no semicolon
}

// the monthly payroll run waiting for a decision
fn build_payroll_item() -> ApprovalItem {
    ApprovalItem {
        kind: "payroll",
        kind_label: "Payroll run",
        initials: "TB",
        title: "November 2026 staff payroll (8 staff)",
        requested_by: "Tunde Bakare",
        requester_role: "Accountant",
        when: "Today, 10:45 AM",
        before: None,
        after: None,
        change: None,
        note: "Total to pay out: ₦1,240,000.00",
        selected: false,
        locked: false,
    } // no semicolon
}

// an expense request made by the owner, shown as not yet decidable
fn build_expense_item() -> ApprovalItem {
    ApprovalItem {
        kind: "expenses",
        kind_label: "Expense",
        initials: "AO",
        title: "Generator diesel purchase (₦350,000)",
        requested_by: "Adaeze Obi (you)",
        requester_role: "Owner",
        when: "Yesterday, 02:00 PM",
        before: None,
        after: None,
        change: None,
        note: "Open question: can an owner approve their own request? Not decided yet.",
        selected: false,
        locked: true,
    } // no semicolon
}

// the mock details for the salary change in the side panel
fn build_review() -> ReviewPanel {
    ReviewPanel {
        person: "Musa Bello",
        requester: "Chinedu Eze",
        requester_initials: "CE",
        requester_role: "Store manager",
        when: "08:30 AM today",
        salary_before: "₦80,000",
        salary_after: "₦100,000",
        change_text: "+₦20,000 / month (+25%)",
        title_before: "Junior receiving assistant",
        title_after: "Inventory associate",
        justification: "Yearly review. Musa now handles all cold-chain deliveries and stock breakage is down 18% this quarter.",
    } // no semicolon
}

// counts requests of one kind
fn count_kind(items: &[ApprovalItem], kind: &str) -> usize {
    items.iter().filter(|item| item.kind == kind).count() // no semicolon
}

// shows the approvals inbox
pub async fn approvals_page() -> ApprovalsPage {
    let items = vec![build_salary_item(), build_payroll_item(), build_expense_item()];
    let payroll_count = count_kind(&items, "payroll");
    let expenses_count = count_kind(&items, "expenses");
    ApprovalsPage {
        active: "approvals",
        items,
        payroll_count,
        expenses_count,
        approved_today: 12,
        rejected_today: 1,
        review: build_review(),
    } // no semicolon
}

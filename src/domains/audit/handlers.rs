use askama_axum::Template;

// one line in the audit table, tone picks the status colour
pub struct AuditRow {
    pub when: &'static str,
    pub day: &'static str,
    pub actor: &'static str,
    pub initials: &'static str,
    pub role: &'static str,
    pub action: &'static str,
    pub target: &'static str,
    pub status: &'static str,
    pub tone: &'static str,
    pub selected: bool,
}

// one changed field shown as before and after
pub struct AuditChange {
    pub field: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

// the side panel for the selected event
pub struct AuditDetail {
    pub event_number: &'static str,
    pub title: &'static str,
    pub when_full: &'static str,
    pub actor: &'static str,
    pub actor_role: &'static str,
    pub approver: &'static str,
    pub approver_note: &'static str,
    pub reason: &'static str,
    pub changes: Vec<AuditChange>,
}

// the audit log page
#[derive(Template)]
#[template(path = "audit/index.html")]
pub struct AuditPage {
    pub active: &'static str,
    pub rows: Vec<AuditRow>,
    pub events_logged: &'static str,
    pub needs_review: u32,
    pub people_today: u32,
    pub detail: AuditDetail,
}

// makes one audit row that is not selected
fn row(
    when: &'static str,
    day: &'static str,
    actor: &'static str,
    initials: &'static str,
    role: &'static str,
    action: &'static str,
    target: &'static str,
    status: &'static str,
    tone: &'static str,
) -> AuditRow {
    AuditRow { when, day, actor, initials, role, action, target, status, tone, selected: false } // no semicolon
}

// the mock events, newest first
fn build_rows() -> Vec<AuditRow> {
    let salary = AuditRow {
        selected: true,
        ..row("Today, 11:24 AM", "Nov 30, 2026", "Chinedu Eze", "CE", "Store manager", "Changed base salary", "Musa Bello", "Approved with PIN", "pin")
    };
    let receipt = row("Today, 09:12 AM", "Nov 30, 2026", "Adaeze Obi", "AO", "Owner", "Changed receipt footer text", "Receipt settings", "Done", "ok");
    let price = row("Nov 29, 06:45 PM", "Yesterday", "Blessing Okonkwo", "BO", "Cashier", "Changed an item's selling price", "Sale INV-88219 (₦4,200 off)", "Needs review", "flag");
    let payroll = row("Nov 29, 02:15 PM", "Yesterday", "Tunde Bakare", "TB", "Accountant", "Requested a payroll run", "November 2026 payroll (8 staff)", "Requested", "ok");
    let blocked = row("Nov 27, 04:30 PM", "3 days ago", "System", "SY", "Automatic", "Wrong PIN entered", "Access change attempt", "Blocked", "blocked");
    vec![salary, receipt, price, payroll, blocked] // no semicolon
}

// the changes listed in the side panel
fn build_changes() -> Vec<AuditChange> {
    let salary = AuditChange { field: "Monthly base salary", before: "₦80,000", after: "₦100,000" };
    let title = AuditChange { field: "Job title", before: "Junior receiving assistant", after: "Inventory associate" };
    vec![salary, title] // no semicolon
}

// the mock details for the selected event
fn build_detail() -> AuditDetail {
    AuditDetail {
        event_number: "Event 94812",
        title: "Staff pay changed",
        when_full: "Nov 30, 2026 • 11:24 AM",
        actor: "Chinedu Eze",
        actor_role: "Store manager",
        approver: "Adaeze Obi",
        approver_note: "Approved with PIN",
        reason: "Yearly review. Musa now handles all cold-chain deliveries and stock breakage is down 18% this quarter.",
        changes: build_changes(),
    } // no semicolon
}

// shows the audit log page
pub async fn audit_page() -> AuditPage {
    AuditPage {
        active: "audit",
        rows: build_rows(),
        events_logged: "1,482",
        needs_review: 2,
        people_today: 6,
        detail: build_detail(),
    } // no semicolon
}

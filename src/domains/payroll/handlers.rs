use crate::domains::format::naira;
use askama_axum::Template;

// the pay date shown for the next run
const PAY_DATE: &str = "31 May 2025";

// what the last completed run paid out in total
const LAST_RUN_TOTAL: u32 = 574500;

// ---------- overview ----------

// one staff member due in the next run, kind is fixed, daily or commission
pub struct DueRow {
    pub name: &'static str,
    pub initials: &'static str,
    pub role: &'static str,
    pub arrangement: &'static str,
    pub kind: &'static str,
    pub schedule: &'static str,
    pub amount: u32,
    pub note: &'static str,
    pub bank: &'static str,
}

impl DueRow {
    // the estimated net pay in naira
    pub fn amount_text(&self) -> String {
        naira(self.amount)
    }

    // true when the staff record has bank details
    pub fn has_bank(&self) -> bool {
        !self.bank.is_empty()
    }
}

// one payroll run in the history, status is draft, awaiting, approved, paying, done or failures
pub struct RunRow {
    pub number: &'static str,
    pub name: &'static str,
    pub date: &'static str,
    pub staff: u32,
    pub total: u32,
    pub status: &'static str,
    pub by: &'static str,
    pub failed: u32,
}

impl RunRow {
    // the run total in naira
    pub fn total_text(&self) -> String {
        naira(self.total)
    }

    // true when some payments in the run failed
    pub fn has_failed(&self) -> bool {
        self.failed > 0
    }

    // the words shown on the status chip
    pub fn status_label(&self) -> &'static str {
        match self.status {
            "draft" => "Draft",
            "awaiting" => "Awaiting approval",
            "approved" => "Approved",
            "paying" => "Paying",
            "done" => "Completed",
            _ => "Completed with failures",
        }
    }

    // the colours of the status chip
    pub fn chip_class(&self) -> &'static str {
        match self.status {
            "draft" => "bg-surface-container-high text-on-surface-variant",
            "awaiting" => "bg-accent-soft text-warning",
            "approved" => "bg-primary-soft text-primary-container",
            "paying" => "bg-secondary-container text-on-secondary-container",
            "done" => "bg-success/10 text-success",
            _ => "bg-error-container text-error",
        }
    }

    // the colour of the small dot on the status chip
    pub fn dot_class(&self) -> &'static str {
        match self.status {
            "draft" => "bg-text-muted",
            "awaiting" => "bg-warning",
            "approved" => "bg-primary-container",
            "paying" => "bg-info",
            "done" => "bg-success",
            _ => "bg-error",
        }
    }

    // the label of the button on the row
    pub fn action_label(&self) -> String {
        match self.status {
            "draft" => String::from("Continue"),
            "awaiting" => String::from("Review and approve"),
            "approved" => String::from("Start payments"),
            "paying" => String::from("View progress"),
            "done" => String::from("Summary"),
            _ => format!("Retry ({})", self.failed),
        }
    }

    // the page the button on the row opens
    pub fn action_href(&self) -> &'static str {
        match self.status {
            "draft" => "/payroll/run",
            "awaiting" => "/payroll/approval",
            _ => "/payroll/payments",
        }
    }
}

// a change to one person's base pay, shown in the pay arrangement drawer
pub struct PayChange {
    pub name: &'static str,
    pub initials: &'static str,
    pub role: &'static str,
    pub current_base: u32,
    pub new_base: u32,
    pub approver: &'static str,
}

impl PayChange {
    // the current base pay in naira
    pub fn current_text(&self) -> String {
        naira(self.current_base)
    }

    // the new base pay in naira
    pub fn new_text(&self) -> String {
        naira(self.new_base)
    }

    // how much the base pay changes
    pub fn change_text(&self) -> String {
        change_text(self.current_base, self.new_base)
    }
}

// one event in the pay history of a person
pub struct PayEvent {
    pub title: &'static str,
    pub date: &'static str,
    pub text: &'static str,
}

// how much the base pay changes, for example +₦10,000 (+10.0%)
fn change_text(current: u32, new: u32) -> String {
    let sign = if new >= current { "+" } else { "-" };
    let difference = new.abs_diff(current);

    if current == 0 {
        return format!("{}{}", sign, naira(difference));
    }

    let percent = difference as f64 * 100.0 / current as f64;
    format!("{}{} ({}{:.1}%)", sign, naira(difference), sign, percent)
}

// how many staff have each kind of arrangement
fn count_kind(rows: &[DueRow], kind: &str) -> usize {
    rows.iter().filter(|row| row.kind == kind).count()
}

// how many runs are in one status
fn count_status(rows: &[RunRow], status: &str) -> usize {
    rows.iter().filter(|row| row.status == status).count()
}

// adds up the estimated pay of everyone due
fn due_total(rows: &[DueRow]) -> u32 {
    rows.iter().map(|row| row.amount).sum()
}

// the mock staff due in the next run
fn mock_due() -> Vec<DueRow> {
    vec![
        DueRow { name: "Chinedu Eze", initials: "CE", role: "Cashier", arrangement: "Fixed monthly", kind: "fixed", schedule: "Last day of the month", amount: 92000, note: "After ₦8,000 deductions", bank: "Kuda ••••4819" },
        DueRow { name: "Blessing Okon", initials: "BO", role: "Sales lead", arrangement: "Fixed + commission", kind: "commission", schedule: "Last day of the month", amount: 140000, note: "Includes ₦65,000 commission", bank: "Access ••••1024" },
        DueRow { name: "Sunday Alabi", initials: "SA", role: "Gateman", arrangement: "Daily rate", kind: "daily", schedule: "Days entered each run", amount: 91000, note: "26 days at ₦3,500", bank: "" },
        DueRow { name: "Emeka Nwosu", initials: "EN", role: "Warehouse officer", arrangement: "Daily rate", kind: "daily", schedule: "Days entered each run", amount: 86000, note: "24 days at ₦4,000, after ₦10,000 deductions", bank: "GTBank ••••3301" },
        DueRow { name: "Fatima Abubakar", initials: "FA", role: "Manager", arrangement: "Fixed monthly", kind: "fixed", schedule: "Last day of the month", amount: 202000, note: "After ₦18,000 deductions", bank: "Zenith ••••7712" },
    ]
}

// the mock payroll runs shown in the history
fn mock_runs() -> Vec<RunRow> {
    vec![
        RunRow { number: "PR-2025-05B", name: "Commission top-up", date: "28 May 2025", staff: 1, total: 20000, status: "draft", by: "Fatima Abubakar", failed: 0 },
        RunRow { number: "PR-2025-05M", name: "May 2025 payroll", date: "28 May 2025", staff: 5, total: 611000, status: "awaiting", by: "Fatima Abubakar", failed: 0 },
        RunRow { number: "PR-2025-04M", name: "April 2025 payroll", date: "30 Apr 2025", staff: 5, total: 574500, status: "done", by: "Fatima Abubakar", failed: 0 },
        RunRow { number: "PR-2025-03M", name: "March 2025 payroll", date: "31 Mar 2025", staff: 5, total: 560000, status: "failures", by: "Fatima Abubakar", failed: 1 },
    ]
}

// the mock pay change shown in the drawer
fn mock_change() -> PayChange {
    PayChange {
        name: "Chinedu Eze",
        initials: "CE",
        role: "Cashier",
        current_base: 100000,
        new_base: 110000,
        approver: "Fatima Abubakar (Manager)",
    }
}

// the mock pay history of the person in the drawer
fn pay_history() -> Vec<PayEvent> {
    vec![
        PayEvent { title: "Base pay raised to ₦100,000", date: "01 Jan 2025", text: "Yearly review. Approved by Adaeze Obi and Fatima Abubakar." },
        PayEvent { title: "Started at ₦80,000", date: "01 Aug 2024", text: "Fixed monthly pay set when the staff record was created." },
    ]
}

#[derive(Template)]
#[template(path = "payroll/index.html")]
pub struct PayrollPage {
    pub active: &'static str,
    pub due: Vec<DueRow>,
    pub runs: Vec<RunRow>,
    pub due_count: usize,
    pub due_total_text: String,
    pub count_fixed: usize,
    pub count_daily: usize,
    pub count_commission: usize,
    pub pay_date: &'static str,
    pub last_total_text: String,
    pub awaiting_count: usize,
    pub change: PayChange,
    pub history: Vec<PayEvent>,
}

// the payroll home with who is due, the run history and the pay arrangement drawer
pub async fn payroll_page() -> PayrollPage {
    let due = mock_due();
    let runs = mock_runs();
    let total = due_total(&due);
    let awaiting = count_status(&runs, "awaiting");

    PayrollPage {
        active: "payroll",
        due_count: due.len(),
        due_total_text: naira(total),
        count_fixed: count_kind(&due, "fixed"),
        count_daily: count_kind(&due, "daily"),
        count_commission: count_kind(&due, "commission"),
        pay_date: PAY_DATE,
        last_total_text: naira(LAST_RUN_TOTAL),
        awaiting_count: awaiting,
        change: mock_change(),
        history: pay_history(),
        due,
        runs,
    }
}

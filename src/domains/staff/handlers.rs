// src/domains/staff/handlers.rs
use askama_axum::Template;

// writes an amount in naira with thousand commas, for example 20000 becomes ₦20,000
fn naira(amount: u32) -> String {
    let digits = amount.to_string();
    let mut grouped = String::new();

    for (index, digit) in digits.chars().enumerate() {
        let digits_left = digits.len() - index;
        if index > 0 && digits_left % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    format!("₦{}", grouped) // no semicolon
}

// removes the spaces from a phone number so it works in a tel link
fn plain_number(phone: &str) -> String {
    phone.replace(' ', "") // no semicolon
}

// takes the first letter of the first two words of a name
fn initials_of(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .collect();

    letters.to_uppercase() // no semicolon
}

// picks the material icon for a department
fn department_icon(department: &str) -> &'static str {
    match department {
        "Store & Sales" => "point_of_sale",
        "Warehouse & Logistics" => "local_shipping",
        "Security & Facilities" => "shield",
        "Finance & Admin" => "account_balance",
        _ => "badge",
    } // no semicolon
}

// ---------- staff directory ----------

// how one person is paid, cycle is monthly, weekly, daily or commission
pub struct PayPlan {
    pub cycle: &'static str,
    pub label: &'static str,
    pub amount: u32,
    pub unit: &'static str,
    pub note: &'static str,
    pub next_date: &'static str,
}

// makes one pay plan
fn pay_plan(
    cycle: &'static str,
    label: &'static str,
    amount: u32,
    unit: &'static str,
    note: &'static str,
    next_date: &'static str,
) -> PayPlan {
    PayPlan { cycle, label, amount, unit, note, next_date } // no semicolon
}

// one staff member, status is active, leave or probation
pub struct StaffRow {
    pub name: &'static str,
    pub initials: String,
    pub code: &'static str,
    pub phone: &'static str,
    pub role: &'static str,
    pub department: &'static str,
    pub pay: PayPlan,
    pub login: bool,
    pub login_note: &'static str,
    pub status: &'static str,
}

impl StaffRow {
    // the pay written for the table, for example ₦65,000 / mo
    pub fn pay_text(&self) -> String {
        if self.pay.amount == 0 {
            return self.pay.note.to_string();
        }

        format!("{} / {}", naira(self.pay.amount), self.pay.unit) // no semicolon
    }

    // the phone number without spaces
    pub fn tel(&self) -> String {
        plain_number(self.phone) // no semicolon
    }

    // roughly what this person costs in one month
    pub fn monthly_cost(&self) -> u32 {
        match self.pay.unit {
            "mo" => self.pay.amount,
            "wk" => self.pay.amount * 4,
            "day" => self.pay.amount * 26,
            _ => 0,
        } // no semicolon
    }

    // the icon of the department
    pub fn icon(&self) -> &'static str {
        department_icon(self.department) // no semicolon
    }
}

#[derive(Template)]
#[template(path = "staff/index.html")]
pub struct StaffPage {
    pub active: &'static str,
    pub staff: Vec<StaffRow>,
    pub active_count: usize,
    pub leave_count: usize,
    pub login_count: usize,
    pub no_login_count: usize,
    pub monthly_payroll: String,
    pub next_pay_date: &'static str,
}

// makes one staff member
#[allow(clippy::too_many_arguments)]
fn staff_member(
    name: &'static str,
    code: &'static str,
    phone: &'static str,
    role: &'static str,
    department: &'static str,
    pay: PayPlan,
    login: bool,
    login_note: &'static str,
    status: &'static str,
) -> StaffRow {
    StaffRow { name, initials: initials_of(name), code, phone, role, department, pay, login, login_note, status } // no semicolon
}

// the mock staff
fn build_staff() -> Vec<StaffRow> {
    let garba = staff_member("Garba Danladi", "STF-001", "0803 492 8812", "Gateman & Facility Guard", "Security & Facilities", pay_plan("monthly", "Monthly", 65000, "mo", "", "Dec 28, 2026"), false, "Physical roster only", "active");
    let blessing = staff_member("Blessing Okonkwo", "STF-004", "0812 345 6701", "Senior Sales Representative", "Store & Sales", pay_plan("monthly", "Monthly + commission", 140000, "mo", "", "Dec 28, 2026"), true, "POS cashier role", "active");
    let chinedu = staff_member("Chinedu Eze", "STF-008", "0703 119 4432", "POS Cashier & Storekeeper", "Store & Sales", pay_plan("monthly", "Monthly", 100000, "mo", "", "Dec 28, 2026"), true, "Storefront cashier", "active");
    let musa = staff_member("Musa Ibrahim", "STF-011", "0818 200 9014", "Delivery Driver", "Warehouse & Logistics", pay_plan("weekly", "Weekly", 28000, "wk", "", "Dec 4, 2026"), true, "Driver app only", "active");
    let folake = staff_member("Folake Adeleke", "STF-015", "0902 441 5567", "Casual Loader & Packaging", "Warehouse & Logistics", pay_plan("daily", "Daily", 5000, "day", "", "Every day"), false, "Daily cash docket", "active");
    let kelechi = staff_member("Kelechi Nwosu", "STF-019", "0805 771 9022", "Market Sales Agent", "Store & Sales", pay_plan("commission", "Commission", 0, "", "10% of collections", "Dec 25, 2026"), true, "Sales agent app", "active");
    let yakubu = staff_member("Yakubu Aliyu", "STF-022", "0809 110 3389", "Night Gate Guard", "Security & Facilities", pay_plan("monthly", "Monthly", 60000, "mo", "", "Dec 28, 2026"), false, "Physical roster only", "active");
    let amina = staff_member("Amina Haruna Bello", "STF-025", "0803 892 4110", "Junior Sales Assistant", "Store & Sales", pay_plan("monthly", "Monthly", 115000, "mo", "", "Dec 28, 2026"), false, "Physical roster only", "probation");
    let tunde = staff_member("Tunde Bakare", "STF-012", "0807 220 6615", "Wholesale Representative", "Store & Sales", pay_plan("monthly", "Monthly", 120000, "mo", "", "Dec 28, 2026"), true, "Sales tablet", "leave");

    vec![garba, blessing, chinedu, musa, folake, kelechi, yakubu, amina, tunde] // no semicolon
}

// counts staff with one status
fn count_status(staff: &[StaffRow], status: &str) -> usize {
    staff.iter().filter(|member| member.status == status).count() // no semicolon
}

// shows the staff directory
pub async fn staff_page() -> StaffPage {
    let staff = build_staff();
    let active_count = staff.iter().filter(|member| member.status != "leave").count();
    let leave_count = count_status(&staff, "leave");
    let login_count = staff.iter().filter(|member| member.login).count();
    let no_login_count = staff.len() - login_count;
    let payroll: u32 = staff
        .iter()
        .filter(|member| member.status != "leave")
        .map(|member| member.monthly_cost())
        .sum();

    StaffPage {
        active: "staff",
        staff,
        active_count,
        leave_count,
        login_count,
        no_login_count,
        monthly_payroll: naira(payroll),
        next_pay_date: "Dec 28, 2026",
    } // no semicolon
}

// ---------- staff profile ----------

// one change in a person's pay, old_pay is 0 for the starting pay
pub struct PayChange {
    pub title: &'static str,
    pub badge: &'static str,
    pub date: &'static str,
    pub old_pay: u32,
    pub new_pay: u32,
    pub reason: &'static str,
    pub approved: &'static str,
}

impl PayChange {
    pub fn old_text(&self) -> String {
        naira(self.old_pay) // no semicolon
    }

    pub fn new_text(&self) -> String {
        naira(self.new_pay) // no semicolon
    }
}

// makes one pay change
fn pay_change(
    title: &'static str,
    badge: &'static str,
    date: &'static str,
    old_pay: u32,
    new_pay: u32,
    reason: &'static str,
    approved: &'static str,
) -> PayChange {
    PayChange { title, badge, date, old_pay, new_pay, reason, approved } // no semicolon
}

// the pay history of the profile
fn build_pay_changes() -> Vec<PayChange> {
    let promotion = pay_change("Promoted to Lead Cashier", "+₦20,000 / mo", "Oct 1, 2026", 80000, 100000, "Added stock counting and afternoon shift reconciliation.", "Approved by Adaeze Obi (Owner)");
    let increment = pay_change("Annual performance increment", "+₦10,000 / mo", "Mar 15, 2026", 70000, 80000, "Finished year one with no drawer shortages.", "Approved by Adaeze Obi (Owner)");
    let start = pay_change("Starting pay", "", "Mar 15, 2025", 0, 70000, "Probation contract confirmed as Junior Storefront Cashier at Yaba Main Branch.", "Contract signed and filed");

    vec![promotion, increment, start] // no semicolon
}

// one duty in the job role of a person
pub struct Duty {
    pub title: &'static str,
    pub tag: &'static str,
    pub detail: &'static str,
}

// makes one duty
fn duty(title: &'static str, tag: &'static str, detail: &'static str) -> Duty {
    Duty { title, tag, detail } // no semicolon
}

// the duties shown on the profile
fn build_duties() -> Vec<Duty> {
    let opening = duty("Open the till and the terminal", "07:45 AM", "Open the POS terminal and check the opening cash float of ₦20,000 before the shop doors open.");
    let checkout = duty("Checkout and receipts", "All day", "Take payment by cash, transfer or card and give a TradeLogs receipt for every sale.");
    let credit = duty("Check credit limits", "Required", "Check the customer's credit limit before any sale on credit. Never go over the limit.");
    let drops = duty("Safe drops", "Over ₦150k", "Move cash to the safe whenever the drawer goes above ₦150,000. Sign the drop envelope with the owner.");
    let tally = duty("Daily stock tally", "06:45 PM", "Count rice, sugar and cooking oil at closing and match the count with the inventory register.");
    let closing = duty("Close the drawer and sign the Z-report", "Before 07:30 PM", "Count the drawer with the owner and sign the Z-report. Write any difference in the audit book.");

    vec![opening, checkout, credit, drops, tally, closing] // no semicolon
}

// one payslip
pub struct Payslip {
    pub month: &'static str,
    pub detail: &'static str,
    pub amount: u32,
}

impl Payslip {
    pub fn amount_text(&self) -> String {
        naira(self.amount) // no semicolon
    }
}

// makes one payslip
fn payslip(month: &'static str, detail: &'static str, amount: u32) -> Payslip {
    Payslip { month, detail, amount } // no semicolon
}

#[derive(Template)]
#[template(path = "staff/profile.html")]
pub struct ProfilePage {
    pub active: &'static str,
    pub name: &'static str,
    pub initials: String,
    pub code: &'static str,
    pub role: &'static str,
    pub department: &'static str,
    pub branch: &'static str,
    pub phone: &'static str,
    pub email: &'static str,
    pub hired: &'static str,
    pub basic_pay: String,
    pub transport_pay: String,
    pub net_pay: String,
    pub basic_percent: u32,
    pub next_payout: &'static str,
    pub bank_name: &'static str,
    pub account_name: &'static str,
    pub account_masked: &'static str,
    pub account_full: &'static str,
    pub changes: Vec<PayChange>,
    pub duties: Vec<Duty>,
    pub payslips: Vec<Payslip>,
}

// shows one staff profile
pub async fn profile_page() -> ProfilePage {
    let name = "Chinedu Eze";
    let basic: u32 = 85000;
    let transport: u32 = 15000;
    let net = basic + transport;
    let basic_percent = basic * 100 / net;
    let november = payslip("November 2026 payroll", "Paid Nov 27, 2026 via Zenith Bank • Ref TRD-PAY-2611-08", 100000);
    let october = payslip("October 2026 payroll", "Paid Oct 26, 2026 via Zenith Bank • Ref TRD-PAY-2610-08", 100000);

    ProfilePage {
        active: "staff",
        name,
        initials: initials_of(name),
        code: "STF-008",
        role: "POS Cashier & Storekeeper (Grade 2)",
        department: "Store & Sales",
        branch: "Ade Stores Ltd • Yaba Main",
        phone: "0703 119 4432",
        email: "chinedu.eze@adestores.ng",
        hired: "Hired Mar 15, 2025 (1 year 8 months)",
        basic_pay: naira(basic),
        transport_pay: naira(transport),
        net_pay: naira(net),
        basic_percent,
        next_payout: "Dec 28, 2026",
        bank_name: "Zenith Bank Plc",
        account_name: "Chinedu Chukwuebuka Eze",
        account_masked: "•••• •••• 4192",
        account_full: "1023 8841 92",
        changes: build_pay_changes(),
        duties: build_duties(),
        payslips: vec![november, october],
    } // no semicolon
}

// ---------- job roles ----------

// one person who holds a job role
pub struct RoleStaff {
    pub name: &'static str,
    pub code: &'static str,
    pub title: &'static str,
    pub status: &'static str,
}

impl RoleStaff {
    pub fn initials(&self) -> String {
        initials_of(self.name) // no semicolon
    }
}

// makes one person for the role roster
fn role_staff(name: &'static str, code: &'static str, title: &'static str, status: &'static str) -> RoleStaff {
    RoleStaff { name, code, title, status } // no semicolon
}

// one job role with its duties and the people who hold it
pub struct JobRole {
    pub id: &'static str,
    pub name: &'static str,
    pub department: &'static str,
    pub icon: &'static str,
    pub summary: &'static str,
    pub needs_pin: bool,
    pub duties: Vec<&'static str>,
    pub staff: Vec<RoleStaff>,
}

impl JobRole {
    // the first letter of the role name
    pub fn letter(&self) -> String {
        self.name.chars().take(1).collect() // no semicolon
    }

    pub fn staff_count(&self) -> usize {
        self.staff.len() // no semicolon
    }

    pub fn duty_count(&self) -> usize {
        self.duties.len() // no semicolon
    }
}

// makes one job role
#[allow(clippy::too_many_arguments)]
fn job_role(
    id: &'static str,
    name: &'static str,
    department: &'static str,
    icon: &'static str,
    summary: &'static str,
    needs_pin: bool,
    duties: Vec<&'static str>,
    staff: Vec<RoleStaff>,
) -> JobRole {
    JobRole { id, name, department, icon, summary, needs_pin, duties, staff } // no semicolon
}

// the mock job roles
fn build_roles() -> Vec<JobRole> {
    let salesperson = job_role(
        "ROL-001", "Salesperson", "Store & Sales", "point_of_sale",
        "Serves customers on the shop floor, records sales, helps with the daily cash count and reports low stock.",
        false,
        vec![
            "Attend to customers warmly and guide them on products",
            "Record sales and issue TradeLogs receipts",
            "Keep the sales area clean and the shelves in order",
            "Report stock shortages to the storekeeper",
        ],
        vec![
            role_staff("Chinedu Eze", "STF-008", "Storefront cashier", "active"),
            role_staff("Blessing Okonkwo", "STF-004", "Senior sales representative", "active"),
            role_staff("Kelechi Nwosu", "STF-019", "Market sales agent", "active"),
            role_staff("Amina Haruna Bello", "STF-025", "Junior sales assistant", "probation"),
        ],
    );
    let gateman = job_role(
        "ROL-002", "Gateman & Facility Guard", "Security & Facilities", "shield",
        "Controls who comes in and out and keeps the shop and warehouse safe.",
        false,
        vec![
            "Check every visitor and vehicle at the gate and write it in the register",
            "Walk round the premises and report anything unusual to the supervisor",
            "Lock the shop and warehouse at closing time",
        ],
        vec![
            role_staff("Garba Danladi", "STF-001", "Day gateman", "active"),
            role_staff("Yakubu Aliyu", "STF-022", "Night gate guard", "active"),
        ],
    );
    let accountant = job_role(
        "ROL-003", "Accountant & Bookkeeper", "Finance & Admin", "account_balance",
        "Keeps the books, matches bank and POS totals and prepares payroll for approval.",
        true,
        vec![
            "Record daily sales and expenses",
            "Match bank and POS totals every day",
            "Prepare payroll batches for the owner to approve",
            "Follow up supplier payments that are due",
            "Keep VAT and PAYE records",
            "Prepare the month-end report for the owner",
        ],
        vec![role_staff("Ifeoma Chukwu", "STF-002", "Accountant", "active")],
    );
    let storekeeper = job_role(
        "ROL-004", "Storekeeper & Inventory", "Warehouse & Logistics", "inventory_2",
        "Receives goods, keeps the stock in order and records every movement.",
        false,
        vec![
            "Receive supplier deliveries and check them against the waybill",
            "Label and shelve new stock",
            "Count stock daily and report any difference",
            "Record damaged or expired stock",
            "Issue stock for orders and dispatch",
        ],
        vec![
            role_staff("Sani Abdullahi", "STF-006", "Head storekeeper", "active"),
            role_staff("Ngozi Anyanwu", "STF-009", "Stock clerk", "active"),
        ],
    );
    let driver = job_role(
        "ROL-005", "Delivery Driver", "Warehouse & Logistics", "local_shipping",
        "Delivers goods to customers and brings back cash and unsold stock.",
        false,
        vec![
            "Load and secure goods before every trip",
            "Deliver on time and get the customer's signature",
            "Keep the vehicle log and report faults",
            "Bring back unsold goods and cash to the store",
        ],
        vec![role_staff("Musa Ibrahim", "STF-011", "Delivery driver", "active")],
    );

    vec![salesperson, gateman, accountant, storekeeper, driver] // no semicolon
}

#[derive(Template)]
#[template(path = "staff/roles.html")]
pub struct RolesPage {
    pub active: &'static str,
    pub roles: Vec<JobRole>,
}

// shows the job roles page
pub async fn roles_page() -> RolesPage {
    RolesPage { active: "staff", roles: build_roles() } // no semicolon
}

// ---------- add staff ----------

#[derive(Template)]
#[template(path = "staff/new.html")]
pub struct NewStaffPage {
    pub active: &'static str,
    pub next_code: &'static str,
    pub roles: Vec<JobRole>,
}

// shows the add staff form
pub async fn new_staff_page() -> NewStaffPage {
    NewStaffPage { active: "staff", next_code: "STF-026", roles: build_roles() } // no semicolon
}

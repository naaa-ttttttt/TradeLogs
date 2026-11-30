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

// ---------- customers list ----------

// one customer in the list, status is overdue, owing, clear or inactive
pub struct CustomerRow {
    pub name: &'static str,
    pub initials: &'static str,
    pub phone: &'static str,
    pub owed: u32,
    pub note: &'static str,
    pub last: &'static str,
    pub status: &'static str,
}

impl CustomerRow {
    // the balance owed written in naira
    pub fn balance(&self) -> String {
        naira(self.owed) // no semicolon
    }

    // the phone number without spaces
    pub fn tel(&self) -> String {
        plain_number(self.phone) // no semicolon
    }

    // true when the customer still owes money
    pub fn owes(&self) -> bool {
        self.owed > 0 // no semicolon
    }
}

#[derive(Template)]
#[template(path = "customers/index.html")]
pub struct CustomersPage {
    pub active: &'static str,
    pub customers: Vec<CustomerRow>,
    pub owing_count: usize,
    pub overdue_count: usize,
    pub inactive_count: usize,
    pub total_owed: String,
    pub overdue_total: String,
}

// makes one customer row
fn customer(
    name: &'static str,
    initials: &'static str,
    phone: &'static str,
    owed: u32,
    note: &'static str,
    last: &'static str,
    status: &'static str,
) -> CustomerRow {
    CustomerRow { name, initials, phone, owed, note, last, status } // no semicolon
}

// the mock customers
fn build_customers() -> Vec<CustomerRow> {
    let ngozi = customer("Ngozi Eze", "NE", "0803 451 8920", 20000, "18 days overdue", "Oct 29, 2026 • Sale INV-9021", "overdue");
    let musa = customer("Musa Bello", "MB", "0812 667 3341", 0, "No balance", "Nov 30, 2026 • Sale INV-9180", "clear");
    let fatima = customer("Alhaja Fatima Dantata", "FD", "0802 119 4488", 65000, "33 days overdue", "Sep 28, 2026 • Sale INV-8812", "overdue");
    let emeka = customer("Emeka Okafor", "EO", "0818 902 3344", 35000, "Due in 4 days", "Nov 20, 2026 • Sale INV-9104", "owing");
    let folake = customer("Folake Adeyemi", "FA", "0705 332 9901", 0, "No balance", "Nov 25, 2026 • Sale INV-9150", "clear");
    let babatunde = customer("Babatunde Lawal", "BL", "0809 443 1122", 22500, "12 days overdue", "Nov 11, 2026 • Sale INV-9087", "overdue");
    let mama = customer("Mama Bassey", "MB", "", 12500, "10 days overdue", "Nov 13, 2026 • Sale INV-8954", "overdue");
    let chichi = customer("Chichi Nwosu", "CN", "0814 555 0192", 0, "No balance", "Aug 14, 2026 • Sale INV-7410", "inactive");

    vec![ngozi, musa, fatima, emeka, folake, babatunde, mama, chichi] // no semicolon
}

// counts customers with one status
fn count_status(customers: &[CustomerRow], status: &str) -> usize {
    customers.iter().filter(|customer| customer.status == status).count() // no semicolon
}

// shows the customers list
pub async fn customers_page() -> CustomersPage {
    let customers = build_customers();
    let owing_count = customers.iter().filter(|customer| customer.owes()).count();
    let overdue_count = count_status(&customers, "overdue");
    let inactive_count = count_status(&customers, "inactive");
    let total_owed: u32 = customers.iter().map(|customer| customer.owed).sum();
    let overdue_total: u32 = customers
        .iter()
        .filter(|customer| customer.status == "overdue")
        .map(|customer| customer.owed)
        .sum();

    CustomersPage {
        active: "customers",
        customers,
        owing_count,
        overdue_count,
        inactive_count,
        total_owed: naira(total_owed),
        overdue_total: naira(overdue_total),
    } // no semicolon
}

// ---------- debts and overdue ----------

// one open debt, overdue_days is 0 when the debt is not late yet
pub struct DebtRow {
    pub customer: &'static str,
    pub initials: &'static str,
    pub phone: &'static str,
    pub sale: &'static str,
    pub owed: u32,
    pub total: u32,
    pub due: &'static str,
    pub overdue_days: u32,
    pub due_in: &'static str,
    pub reminder: &'static str,
    pub reminder_tone: &'static str,
    pub call_note: &'static str,
}

impl DebtRow {
    pub fn owed_text(&self) -> String {
        naira(self.owed) // no semicolon
    }

    pub fn total_text(&self) -> String {
        naira(self.total) // no semicolon
    }

    // what the customer has paid so far on this sale
    pub fn paid_text(&self) -> String {
        naira(self.total - self.owed) // no semicolon
    }

    pub fn tel(&self) -> String {
        plain_number(self.phone) // no semicolon
    }

    pub fn is_overdue(&self) -> bool {
        self.overdue_days > 0 // no semicolon
    }

    // the late or due-soon label
    pub fn timing_label(&self) -> String {
        if self.is_overdue() {
            format!("{} days overdue", self.overdue_days)
        } else {
            self.due_in.to_string()
        }
    }
}

#[derive(Template)]
#[template(path = "customers/debts.html")]
pub struct DebtsPage {
    pub active: &'static str,
    pub rows: Vec<DebtRow>,
    pub total_owed: String,
    pub overdue_total: String,
    pub overdue_count: usize,
    pub critical_count: usize,
    pub soon_total: String,
    pub soon_count: usize,
    pub repaid_month: &'static str,
    pub repaid_count: u32,
}

// makes one debt that is not late and has no reminder yet
fn debt(
    customer: &'static str,
    initials: &'static str,
    phone: &'static str,
    sale: &'static str,
    owed: u32,
    total: u32,
    due: &'static str,
) -> DebtRow {
    DebtRow {
        customer,
        initials,
        phone,
        sale,
        owed,
        total,
        due,
        overdue_days: 0,
        due_in: "",
        reminder: "",
        reminder_tone: "ok",
        call_note: "No call yet",
    } // no semicolon
}

// the mock open debts, most overdue first
fn build_debts() -> Vec<DebtRow> {
    let fatima = DebtRow {
        overdue_days: 33,
        reminder: "Reminder failed on Oct 28",
        reminder_tone: "fail",
        call_note: "Visit planned for Thursday morning (Chinedu, 2 days ago)",
        ..debt("Alhaja Fatima Dantata", "FD", "0802 119 4488", "INV-8812", 65000, 65000, "Oct 28, 2026")
    };
    let ngozi = DebtRow {
        overdue_days: 18,
        reminder: "Due-date reminder sent Nov 12",
        call_note: "Promised a bank transfer once her goods arrive (Adaeze, yesterday)",
        ..debt("Ngozi Eze", "NE", "0803 451 8920", "INV-9021", 20000, 35000, "Nov 12, 2026")
    };
    let babatunde = DebtRow {
        overdue_days: 12,
        reminder: "Due-date reminder sent Nov 18",
        call_note: "Asked for 5 more days (Blessing, today)",
        ..debt("Babatunde Lawal", "BL", "0809 443 1122", "INV-9087", 22500, 32500, "Nov 18, 2026")
    };
    let mama = DebtRow {
        overdue_days: 10,
        reminder: "No phone number on file",
        reminder_tone: "none",
        call_note: "Paper notice taken to the shop (Ibrahim, Nov 26)",
        ..debt("Mama Bassey", "MB", "", "INV-8954", 12500, 17500, "Nov 20, 2026")
    };
    let emeka = DebtRow {
        due_in: "Due in 4 days",
        reminder: "Reminder goes out Dec 1",
        reminder_tone: "scheduled",
        ..debt("Emeka Okafor", "EO", "0818 902 3344", "INV-9104", 35000, 35000, "Dec 4, 2026")
    };

    vec![fatima, ngozi, babatunde, mama, emeka] // no semicolon
}

// adds up what is owed on late or not-yet-late debts
fn total_of(rows: &[DebtRow], overdue: bool) -> u32 {
    rows.iter()
        .filter(|row| row.is_overdue() == overdue)
        .map(|row| row.owed)
        .sum() // no semicolon
}

// counts late or not-yet-late debts
fn count_of(rows: &[DebtRow], overdue: bool) -> usize {
    rows.iter().filter(|row| row.is_overdue() == overdue).count() // no semicolon
}

// shows the debts page
pub async fn debts_page() -> DebtsPage {
    let rows = build_debts();
    let critical_count = rows.iter().filter(|row| row.overdue_days > 30).count();

    DebtsPage {
        active: "customers",
        total_owed: naira(total_of(&rows, true) + total_of(&rows, false)),
        overdue_total: naira(total_of(&rows, true)),
        overdue_count: count_of(&rows, true),
        critical_count,
        soon_total: naira(total_of(&rows, false)),
        soon_count: count_of(&rows, false),
        repaid_month: "₦95,000",
        repaid_count: 6,
        rows,
    } // no semicolon
}

// ---------- customer profile ----------

// one sale on credit shown on the profile
pub struct ProfileDebt {
    pub sale: &'static str,
    pub items: &'static str,
    pub owed: u32,
    pub total: u32,
    pub due: &'static str,
    pub overdue_days: u32,
}

impl ProfileDebt {
    pub fn owed_text(&self) -> String {
        naira(self.owed) // no semicolon
    }

    pub fn total_text(&self) -> String {
        naira(self.total) // no semicolon
    }

    pub fn paid_text(&self) -> String {
        naira(self.total - self.owed) // no semicolon
    }

    // how much of the sale is paid, as a whole percent
    pub fn paid_percent(&self) -> u32 {
        (self.total - self.owed) * 100 / self.total // no semicolon
    }

    pub fn settled(&self) -> bool {
        self.owed == 0 // no semicolon
    }
}

// one label and value in the details card
pub struct DetailField {
    pub label: &'static str,
    pub value: &'static str,
}

// one event in the history, kind is sale, payment or reminder
pub struct ActivityItem {
    pub kind: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub when: &'static str,
}

// one reminder text sent to the customer
pub struct ReminderItem {
    pub when: &'static str,
    pub text: &'static str,
    pub status: &'static str,
}

#[derive(Template)]
#[template(path = "customers/profile.html")]
pub struct ProfilePage {
    pub active: &'static str,
    pub name: &'static str,
    pub initials: &'static str,
    pub phone: &'static str,
    pub tel: String,
    pub email: &'static str,
    pub address: &'static str,
    pub since: &'static str,
    pub sales_count: u32,
    pub balance: String,
    pub total_bought: String,
    pub total_paid: String,
    pub overdue_days: u32,
    pub open_sale: &'static str,
    pub open_amount: u32,
    pub debts: Vec<ProfileDebt>,
    pub details: Vec<DetailField>,
    pub notes: &'static str,
    pub notes_by: &'static str,
    pub activity: Vec<ActivityItem>,
    pub reminders: Vec<ReminderItem>,
}

// the credit sales for this customer
fn build_profile_debts() -> Vec<ProfileDebt> {
    let open = ProfileDebt {
        sale: "INV-9021",
        items: "Packaged grains (50kg bag x 4)",
        owed: 20000,
        total: 35000,
        due: "Nov 12, 2026",
        overdue_days: 18,
    };
    let settled = ProfileDebt {
        sale: "INV-8760",
        items: "Vegetable cooking oil (25L)",
        owed: 0,
        total: 45000,
        due: "Oct 5, 2026",
        overdue_days: 0,
    };

    vec![open, settled] // no semicolon
}

// the biodata and the customer fields the organisation set up
fn build_details() -> Vec<DetailField> {
    vec![
        DetailField { label: "Phone", value: "0803 451 8920" },
        DetailField { label: "Registered by", value: "Blessing Okonkwo" },
        DetailField { label: "Market or association", value: "Tejuosho Market Women's Association" },
        DetailField { label: "Delivery day", value: "Tuesday" },
        DetailField { label: "Guarantor name", value: "Alhaji Salami Bello" },
        DetailField { label: "Prefers phone calls", value: "Yes" },
    ] // no semicolon
}

// the history, newest first
fn build_activity() -> Vec<ActivityItem> {
    let payment = ActivityItem {
        kind: "payment",
        title: "Part payment recorded",
        text: "₦15,000 on INV-9021, recorded by Chinedu Eze.",
        when: "Nov 20, 2026, 03:20 PM",
    };
    let due_day = ActivityItem {
        kind: "reminder",
        title: "Due-date reminder sent",
        text: "Text message for ₦20,000 on INV-9021.",
        when: "Nov 12, 2026, 08:00 AM",
    };
    let before = ActivityItem {
        kind: "reminder",
        title: "Reminder sent 3 days before",
        text: "Text message for ₦35,000 on INV-9021.",
        when: "Nov 9, 2026, 08:00 AM",
    };
    let sale = ActivityItem {
        kind: "sale",
        title: "Credit sale INV-9021",
        text: "₦35,000, due in 14 days. Handled by Blessing Okonkwo.",
        when: "Oct 29, 2026, 09:44 AM",
    };

    vec![payment, due_day, before, sale] // no semicolon
}

// the reminder texts sent so far
fn build_reminders() -> Vec<ReminderItem> {
    let due_day = ReminderItem {
        when: "Nov 12, 2026",
        text: "Dear Ngozi, your balance of ₦35,000 at Ade Stores is due today. Please pay or call 0803 123 4567.",
        status: "Delivered",
    };
    let before = ReminderItem {
        when: "Nov 9, 2026",
        text: "Dear Ngozi, your balance of ₦35,000 at Ade Stores is due in 3 days (Nov 12). Please pay or call 0803 123 4567.",
        status: "Delivered",
    };

    vec![due_day, before] // no semicolon
}

// shows the customer profile
pub async fn profile_page() -> ProfilePage {
    ProfilePage {
        active: "customers",
        name: "Ngozi Eze",
        initials: "NE",
        phone: "0803 451 8920",
        tel: plain_number("0803 451 8920"),
        email: "ngozi.eze@example.com",
        address: "Shop 4, Tejuosho Market, Yaba, Lagos",
        since: "March 2023",
        sales_count: 32,
        balance: naira(20000),
        total_bought: naira(480000),
        total_paid: naira(460000),
        overdue_days: 18,
        open_sale: "INV-9021",
        open_amount: 20000,
        debts: build_profile_debts(),
        details: build_details(),
        notes: "Buys grains every week. Promised a bank transfer once her goods clear at the port.",
        notes_by: "Adaeze Obi, Nov 20, 2026",
        activity: build_activity(),
        reminders: build_reminders(),
    } // no semicolon
}

// ---------- customer fields and add customer ----------

// one customer field the organisation set up, kind is text, number, date, dropdown or yesno
pub struct CustomField {
    pub label: &'static str,
    pub kind: &'static str,
    pub kind_label: &'static str,
    pub options: Vec<&'static str>,
    pub required: bool,
    pub visible: bool,
    pub hint: &'static str,
}

// one field type the owner can pick in the side panel
pub struct FieldKind {
    pub key: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub icon: &'static str,
}

#[derive(Template)]
#[template(path = "customers/fields.html")]
pub struct FieldsPage {
    pub active: &'static str,
    pub fields: Vec<CustomField>,
    pub kinds: Vec<FieldKind>,
    pub shown_count: usize,
    pub hidden_count: usize,
}

// a customer who already has the phone number typed on the add page
pub struct ExistingMatch {
    pub name: &'static str,
    pub phone: &'static str,
    pub since: &'static str,
    pub balance: String,
}

#[derive(Template)]
#[template(path = "customers/new.html")]
pub struct NewCustomerPage {
    pub active: &'static str,
    pub fields: Vec<CustomField>,
    pub existing: ExistingMatch,
}

// makes one optional field that is shown on forms
fn field(
    label: &'static str,
    kind: &'static str,
    kind_label: &'static str,
    hint: &'static str,
) -> CustomField {
    CustomField { label, kind, kind_label, options: vec![], required: false, visible: true, hint } // no semicolon
}

// the mock customer fields
fn build_fields() -> Vec<CustomField> {
    let market = field("Market or association", "text", "Text", "The market or group the customer belongs to.");
    let birthday = field("Date of birth", "date", "Date", "Day and month are enough.");
    let delivery = CustomField {
        options: vec!["Monday", "Tuesday", "Thursday", "Saturday"],
        ..field("Delivery day", "dropdown", "Dropdown", "The day this customer gets deliveries.")
    };
    let guarantor = CustomField {
        required: true,
        ..field("Guarantor name", "text", "Text", "Someone who can vouch for this customer.")
    };
    let calls = field("Prefers phone calls", "yesno", "Yes or No", "Helps staff when following up a debt.");
    let old_number = CustomField {
        visible: false,
        ..field("Old account number", "number", "Number", "From the paper record book.")
    };

    vec![market, birthday, delivery, guarantor, calls, old_number] // no semicolon
}

// the five simple field types
fn build_kinds() -> Vec<FieldKind> {
    vec![
        FieldKind { key: "text", label: "Text", hint: "Short answer", icon: "short_text" },
        FieldKind { key: "number", label: "Number", hint: "Amounts, counts", icon: "pin" },
        FieldKind { key: "date", label: "Date", hint: "Day and month", icon: "calendar_today" },
        FieldKind { key: "dropdown", label: "Dropdown", hint: "Pick from a list", icon: "arrow_drop_down_circle" },
        FieldKind { key: "yesno", label: "Yes or No", hint: "A simple check", icon: "toggle_on" },
    ] // no semicolon
}

// shows the customer fields page
pub async fn fields_page() -> FieldsPage {
    let fields = build_fields();
    let shown_count = fields.iter().filter(|field| field.visible).count();
    let hidden_count = fields.len() - shown_count;

    FieldsPage {
        active: "customers",
        fields,
        kinds: build_kinds(),
        shown_count,
        hidden_count,
    } // no semicolon
}

// shows the add customer page, filled in so the duplicate warning is visible
pub async fn new_customer_page() -> NewCustomerPage {
    let existing = ExistingMatch {
        name: "Ngozi Eze",
        phone: "0803 451 8920",
        since: "March 2023",
        balance: naira(20000),
    };

    NewCustomerPage {
        active: "customers",
        fields: build_fields(),
        existing,
    } // no semicolon
}

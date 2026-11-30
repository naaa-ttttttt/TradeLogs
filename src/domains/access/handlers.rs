use askama_axum::Template;

// one person who has an account
pub struct StaffUser {
    pub name: &'static str,
    pub initials: &'static str,
    pub email: &'static str,
    pub phone: &'static str,
    pub job_title: &'static str,
    pub access: &'static str,
    pub last_sign_in: &'static str,
    pub active: bool,
    pub is_you: bool,
}

// one invitation that has not been accepted yet
pub struct Invitation {
    pub email: &'static str,
    pub initials: &'static str,
    pub phone: &'static str,
    pub job_title: &'static str,
    pub access: &'static str,
    pub invited_by: &'static str,
    pub sent: &'static str,
}

// the users page with its two tabs
#[derive(Template)]
#[template(path = "access/users.html")]
pub struct UsersPage {
    pub active: &'static str,
    pub business_name: &'static str,
    pub users: Vec<StaffUser>,
    pub invitations: Vec<Invitation>,
    pub access_options: Vec<&'static str>,
    pub active_count: usize,
    pub deactivated_count: usize,
}

// one on/off row inside a permission group
pub struct PermissionRow {
    pub label: &'static str,
    pub hint: &'static str,
    pub needs_pin: bool,
    pub on: bool,
}

// a group of permission rows, one accordion on the page
pub struct PermissionGroup {
    pub id: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub open: bool,
    pub rows: Vec<PermissionRow>,
}

impl PermissionGroup {
    // counts how many rows in this group are switched on
    pub fn on_count(&self) -> usize {
        self.rows.iter().filter(|row| row.on).count() // no semicolon
    }
}

// one starter bundle button
pub struct Bundle {
    pub name: &'static str,
    pub hint: &'static str,
    pub icon: &'static str,
    pub selected: bool,
}

// the edit permissions page for one person
#[derive(Template)]
#[template(path = "access/permissions.html")]
pub struct PermissionsPage {
    pub active: &'static str,
    pub person_name: &'static str,
    pub person_initials: &'static str,
    pub job_title: &'static str,
    pub email: &'static str,
    pub phone: &'static str,
    pub bundles: Vec<Bundle>,
    pub groups: Vec<PermissionGroup>,
    pub pin_count: usize,
}

// makes an active user who is not the signed-in person
fn user(
    name: &'static str,
    initials: &'static str,
    email: &'static str,
    phone: &'static str,
    job_title: &'static str,
    access: &'static str,
    last_sign_in: &'static str,
) -> StaffUser {
    StaffUser { name, initials, email, phone, job_title, access, last_sign_in, active: true, is_you: false } // no semicolon
}

// the mock list of people with accounts
fn build_users() -> Vec<StaffUser> {
    let you = StaffUser {
        is_you: true,
        ..user("Adaeze Obi", "AO", "adaeze.obi@adestores.ng", "+234 803 123 4567", "Owner", "Owner", "Active now")
    };
    let manager = user("Chinedu Eze", "CE", "chinedu.e@adestores.ng", "+234 814 552 1109", "Store manager", "Manager", "Today, 09:15 AM");
    let cashier = user("Blessing Okonkwo", "BO", "blessing.o@adestores.ng", "+234 901 884 2231", "Cashier", "Cashier", "Today, 11:30 AM");
    let accountant = user("Tunde Bakare", "TB", "tunde@adestores.ng", "+234 802 771 9900", "Accountant", "Custom", "Yesterday, 05:20 PM");
    let clerk = user("Fatima Bello", "FB", "fatima.b@adestores.ng", "+234 813 664 0021", "Inventory clerk", "Custom", "2 days ago");
    let former = StaffUser {
        active: false,
        ..user("Emeka Nnamdi", "EN", "emeka.n@adestores.ng", "+234 705 441 0022", "Cashier", "Cashier", "3 weeks ago")
    };
    vec![you, manager, cashier, accountant, clerk, former] // no semicolon
}

// the mock list of invitations waiting to be accepted
fn build_invitations() -> Vec<Invitation> {
    let first = Invitation {
        email: "kalu.sunday@gmail.com",
        initials: "KS",
        phone: "+234 812 990 4455",
        job_title: "Cashier",
        access: "Cashier",
        invited_by: "Adaeze Obi",
        sent: "4 days ago",
    };
    let second = Invitation {
        email: "amina.yusuf@adestores.ng",
        initials: "AY",
        phone: "+234 809 332 1199",
        job_title: "Inventory clerk",
        access: "Custom",
        invited_by: "Chinedu Eze",
        sent: "6 days ago",
    };
    vec![first, second] // no semicolon
}

// counts users whose account is switched on
fn count_active(users: &[StaffUser]) -> usize {
    users.iter().filter(|user| user.active).count() // no semicolon
}

// shows the users page
pub async fn users_page() -> UsersPage {
    let users = build_users();
    let active_count = count_active(&users);
    let deactivated_count = users.len() - active_count;
    UsersPage {
        active: "settings",
        business_name: "Ade Stores Ltd",
        users,
        invitations: build_invitations(),
        access_options: vec!["Owner", "Manager", "Cashier", "Custom"],
        active_count,
        deactivated_count,
    } // no semicolon
}

// makes one permission row
fn row(label: &'static str, hint: &'static str, needs_pin: bool, on: bool) -> PermissionRow {
    PermissionRow { label, hint, needs_pin, on } // no semicolon
}

// makes one permission group
fn group(
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    summary: &'static str,
    open: bool,
    rows: Vec<PermissionRow>,
) -> PermissionGroup {
    PermissionGroup { id, icon, title, summary, open, rows } // no semicolon
}

// the four starter bundles, cashier is the one picked
fn build_bundles() -> Vec<Bundle> {
    let owner = Bundle { name: "Owner", hint: "Everything", icon: "shield_person", selected: false };
    let manager = Bundle { name: "Manager", hint: "Day-to-day running", icon: "supervisor_account", selected: false };
    let cashier = Bundle { name: "Cashier", hint: "Sales at the till", icon: "point_of_sale", selected: true };
    let custom = Bundle { name: "Custom", hint: "Pick each switch", icon: "tune", selected: false };
    vec![owner, manager, cashier, custom] // no semicolon
}

// the permission groups with the cashier starting values
fn build_groups() -> Vec<PermissionGroup> {
    let sales = group("sales", "point_of_sale", "Sales", "Selling, receipts and part payments", true, vec![
        row("Record sales and print receipts", "Normal checkout at the till.", false, true),
        row("Record part payments and balances", "Take part payment and leave a balance owed.", false, true),
        row("Change an item's selling price", "Sell below or above the listed price.", true, false),
    ]);
    let customers = group("customers", "group", "Customers", "Customer list and credit", false, vec![
        row("View customers", "Search customers by name or phone number.", false, true),
        row("Add a customer", "Create a new customer while selling.", false, true),
        row("Change a customer's credit limit", "A risky change to what a customer can owe.", true, false),
    ]);
    let stock = group("stock", "inventory_2", "Items and stock", "Item list, counts and write-offs", false, vec![
        row("View items and stock levels", "See prices and what is on the shelf.", false, true),
        row("Count stock", "Enter a physical stock count.", false, false),
        row("Adjust stock or write off items", "Damaged, expired or missing goods.", true, false),
    ]);
    let finance = group("finance", "account_balance_wallet", "Finance", "Cash, payments and expenses", false, vec![
        row("View today's cash and payments", "Needed to hand over at the end of a shift.", false, true),
        row("View full finance records", "Company-wide money records.", true, false),
        row("Record expenses", "Money paid out of the business.", true, false),
    ]);
    let staff = group("staff", "badge", "Staff and payroll", "Staff list, pay and salaries", false, vec![
        row("View the staff list", "Names and job titles only.", false, true),
        row("Edit staff details and pay", "Pay rates and personal details.", true, false),
        row("Approve salary payments", "Release money for a payroll run.", true, false),
    ]);
    let forms = group("forms", "description", "Forms and imports", "Forms and file imports", false, vec![
        row("Fill in forms", "Submit forms and checklists.", false, true),
        row("Import items or records from a file", "Bring in many records at once.", true, false),
    ]);
    let system = group("system", "tune", "Settings and audit", "Business settings and the audit log", false, vec![
        row("Invite staff or change access", "Decide who can do what.", true, false),
        row("Change business settings", "Business details and receipt settings.", true, false),
        row("View the audit log", "The record of who did what.", true, false),
    ]);
    vec![sales, customers, stock, finance, staff, forms, system] // no semicolon
}

// counts every row that needs a PIN across all groups
fn count_pin_rows(groups: &[PermissionGroup]) -> usize {
    let total: usize = groups
        .iter()
        .map(|group| group.rows.iter().filter(|row| row.needs_pin).count())
        .sum();
    total // no semicolon
}

// shows the edit permissions page
pub async fn permissions_page() -> PermissionsPage {
    let groups = build_groups();
    let pin_count = count_pin_rows(&groups);
    PermissionsPage {
        active: "settings",
        person_name: "Blessing Okonkwo",
        person_initials: "BO",
        job_title: "Cashier",
        email: "blessing.o@adestores.ng",
        phone: "+234 901 884 2231",
        bundles: build_bundles(),
        groups,
        pin_count,
    } // no semicolon
}

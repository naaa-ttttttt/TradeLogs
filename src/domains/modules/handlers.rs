use askama_axum::Template;

// one always-on module card
pub struct CoreModule {
    pub name: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
}

// one optional module card, active is the starting state of its switch
pub struct OptionalModule {
    pub name: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub active: bool,
    pub needs: Option<&'static str>,
    pub locked_reason: Option<&'static str>,
}

// the modules page, active tells the sidebar which item to highlight
#[derive(Template)]
#[template(path = "modules/index.html")]
pub struct ModulesPage {
    pub active: &'static str,
    pub business_name: &'static str,
    pub core: Vec<CoreModule>,
    pub optional: Vec<OptionalModule>,
}

// makes one core module card
fn core(name: &'static str, description: &'static str, icon: &'static str) -> CoreModule {
    CoreModule { name, description, icon } // no semicolon
}

// makes one optional module card with no dependency and no lock
fn optional(
    name: &'static str,
    description: &'static str,
    icon: &'static str,
    active: bool,
) -> OptionalModule {
    OptionalModule { name, description, icon, active, needs: None, locked_reason: None } // no semicolon
}

// the five modules that can never be switched off
fn build_core_modules() -> Vec<CoreModule> {
    let customers = core("Customers", "Customer profiles, credit records and balances owed.", "group");
    let sales = core("Sales", "Record sales, receipts and part payments.", "point_of_sale");
    let finance = core("Finance", "Track money in, money out and money owed.", "account_balance_wallet");
    let access = core("Users and permissions", "Control who can do what, and approvals.", "admin_panel_settings");
    let audit = core("Audit", "A read-only record of who did what and when.", "history");
    vec![customers, sales, finance, access, audit] // no semicolon
}

// the four modules the owner can show or hide
fn build_optional_modules() -> Vec<OptionalModule> {
    let inventory = optional("Inventory", "Stock levels and low-stock alerts.", "inventory_2", true);
    let staff = optional("Staff and job roles", "Staff profiles and job titles.", "badge", true);
    let forms = optional("Forms", "Custom forms and checklists for your business.", "description", false);

    // payroll depends on staff and is locked while a run is open
    let payroll = OptionalModule {
        needs: Some("Needs the Staff module"),
        locked_reason: Some("Finish the payroll run in progress first."),
        ..optional("Payroll", "Run monthly salaries and staff payments.", "payments", true)
    };

    vec![inventory, staff, payroll, forms] // no semicolon
}

// shows the modules page
pub async fn modules_page() -> ModulesPage {
    ModulesPage {
        active: "settings",
        business_name: "Ade Stores Ltd",
        core: build_core_modules(),
        optional: build_optional_modules(),
    } // no semicolon
}

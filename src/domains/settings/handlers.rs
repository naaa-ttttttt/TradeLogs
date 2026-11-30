use askama_axum::Template;

// one option in the business type dropdown
pub struct CategoryOption {
    pub name: &'static str,
    pub selected: bool,
}

#[derive(Template)]
#[template(path = "settings/index.html")]
pub struct SettingsPage {
    pub active: &'static str,
    pub organisation_name: &'static str,
    pub organisation_initials: &'static str,
    pub address: &'static str,
    pub phone: &'static str,
    pub email: &'static str,
    pub categories: Vec<CategoryOption>,
    pub welcome_message: &'static str,
    pub footer_note: &'static str,
    pub last_saved: &'static str,
}

// the business types, with the current one marked
fn build_categories() -> Vec<CategoryOption> {
    let retail = CategoryOption { name: "Retail", selected: true };
    let food = CategoryOption { name: "Food", selected: false };
    let salon = CategoryOption { name: "Salon", selected: false };
    let health = CategoryOption { name: "Health centre", selected: false };
    let services = CategoryOption { name: "Services", selected: false };
    let other = CategoryOption { name: "Other", selected: false };

    vec![retail, food, salon, health, services, other]
}

pub async fn settings_page() -> SettingsPage {
    let page = SettingsPage {
        active: "settings",
        organisation_name: "Ade Stores",
        organisation_initials: "AS",
        address: "14 Marina Road, Lagos Island, Lagos State",
        phone: "0803 123 4567",
        email: "contact@adestores.ng",
        categories: build_categories(),
        welcome_message: "Thank you for shopping with us!",
        footer_note: "Goods can be returned within 7 days with this receipt.",
        last_saved: "12 minutes ago by Adaeze Obi",
    };

    page
}

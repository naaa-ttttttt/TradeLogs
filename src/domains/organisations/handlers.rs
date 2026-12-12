use askama_axum::Template;
use axum::{extract::Path, http::StatusCode, response::Redirect};

// mock signed-in person until real sessions exist
const MOCK_INITIALS: &str = "A";
const MOCK_FIRST_NAME: &str = "Adaeze";

// one organisation the person belongs to
pub struct Organisation {
    pub slug: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub icon: &'static str,
}

#[derive(Template)]
#[template(path = "organisations/index.html")]
pub struct OrganisationListPage {
    pub initials: &'static str,
    pub first_name: &'static str,
    pub organisations: Vec<Organisation>,
}

#[derive(Template)]
#[template(path = "organisations/sign_in.html")]
pub struct OrganisationSignInPage {
    pub initials: &'static str,
    pub organisation: Organisation,
}

#[derive(Template)]
#[template(path = "organisations/create_passcode.html")]
pub struct CreatePasscodePage {
    pub initials: &'static str,
    pub organisation: Organisation,
}

#[derive(Template)]
#[template(path = "organisations/forgot_passcode.html")]
pub struct ForgotPasscodePage {
    pub initials: &'static str,
    pub organisation: Organisation,
}

#[derive(Template)]
#[template(path = "organisations/reset_passcode.html")]
pub struct ResetPasscodePage {
    pub initials: &'static str,
    pub organisation: Organisation,
}

#[derive(Template)]
#[template(path = "organisations/change_passcode.html")]
pub struct ChangePasscodePage {
    pub initials: &'static str,
    pub organisation: Organisation,
}

// mock organisations for the list
fn build_organisations() -> Vec<Organisation> {
    let stores = Organisation { slug: "ade-stores", name: "Ade Stores", role: "Owner", icon: "storefront" };
    let foods = Organisation { slug: "sunrise-foods", name: "Sunrise Foods", role: "Staff", icon: "restaurant" };
    let wholesale = Organisation { slug: "wuse-wholesale", name: "Wuse Wholesale", role: "Admin", icon: "warehouse" };

    vec![stores, foods, wholesale]
}

// find one organisation by its slug, or answer not found
fn find_organisation(slug: &str) -> Result<Organisation, StatusCode> {
    let organisations = build_organisations();
    let found = organisations.into_iter().find(|organisation| organisation.slug == slug);

    found.ok_or(StatusCode::NOT_FOUND)
}

pub async fn list_page() -> OrganisationListPage {
    OrganisationListPage {
        initials: MOCK_INITIALS,
        first_name: MOCK_FIRST_NAME,
        organisations: build_organisations(),
    }
}

pub async fn sign_in_page(Path(slug): Path<String>) -> Result<OrganisationSignInPage, StatusCode> {
    let organisation = find_organisation(&slug)?;
    let page = OrganisationSignInPage { initials: MOCK_INITIALS, organisation };

    Ok(page)
}

pub async fn create_passcode_page(Path(slug): Path<String>) -> Result<CreatePasscodePage, StatusCode> {
    let organisation = find_organisation(&slug)?;
    let page = CreatePasscodePage { initials: MOCK_INITIALS, organisation };

    Ok(page)
}

pub async fn forgot_passcode_page(Path(slug): Path<String>) -> Result<ForgotPasscodePage, StatusCode> {
    let organisation = find_organisation(&slug)?;
    let page = ForgotPasscodePage { initials: MOCK_INITIALS, organisation };

    Ok(page)
}

pub async fn reset_passcode_page(Path(slug): Path<String>) -> Result<ResetPasscodePage, StatusCode> {
    let organisation = find_organisation(&slug)?;
    let page = ResetPasscodePage { initials: MOCK_INITIALS, organisation };

    Ok(page)
}

pub async fn change_passcode_page(Path(slug): Path<String>) -> Result<ChangePasscodePage, StatusCode> {
    let organisation = find_organisation(&slug)?;
    let page = ChangePasscodePage { initials: MOCK_INITIALS, organisation };

    Ok(page)
}

// mock sign-in: go straight to the dashboard
pub async fn submit_sign_in() -> Redirect {
    Redirect::to("/dashboard")
}

// after creating or resetting a passcode, sign in with it
pub async fn submit_new_passcode(Path(slug): Path<String>) -> Redirect {
    let sign_in_path = format!("/organisations/{slug}/sign-in");

    Redirect::to(&sign_in_path)
}

pub async fn submit_passcode_change() -> Redirect {
    Redirect::to("/dashboard")
}

// one tile in the business type grid
pub struct BusinessType {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

#[derive(Template)]
#[template(path = "organisations/new.html")]
pub struct NewOrganisationPage {
    pub initials: &'static str,
    pub business_types: Vec<BusinessType>,
}

// the business types a person can pick
fn build_business_types() -> Vec<BusinessType> {
    let retail = BusinessType { key: "retail", label: "Retail", icon: "shopping_cart" };
    let food = BusinessType { key: "food", label: "Food", icon: "restaurant" };
    let salon = BusinessType { key: "salon", label: "Salon", icon: "content_cut" };
    let health = BusinessType { key: "health", label: "Health centre", icon: "local_hospital" };
    let services = BusinessType { key: "services", label: "Services", icon: "handshake" };
    let other = BusinessType { key: "other", label: "Other", icon: "more_horiz" };

    vec![retail, food, salon, health, services, other]
}

pub async fn new_page() -> NewOrganisationPage {
    NewOrganisationPage { initials: MOCK_INITIALS, business_types: build_business_types() }
}

// mock creation: the owner sets a passcode next
pub async fn submit_new_organisation() -> Redirect {
    Redirect::to("/organisations/ade-stores/passcode/create")
}

// after the first passcode, show the setup checklist
pub async fn submit_first_passcode() -> Redirect {
    Redirect::to("/onboarding")
}

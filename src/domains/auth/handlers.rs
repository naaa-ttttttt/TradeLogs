use askama_axum::Template;
use axum::response::Redirect;

// sign-in has no data yet, so the page is an empty struct
#[derive(Template)]
#[template(path = "auth/sign_in.html")]
pub struct SignInPage;

#[derive(Template)]
#[template(path = "auth/register.html")]
pub struct RegisterPage;

// one row of the setup checklist
pub struct OnboardingStep {
    pub number: usize,
    pub title: &'static str,
    pub description: &'static str,
    pub status: &'static str,
    pub icon: &'static str,
    pub action_label: &'static str,
    pub action_icon: &'static str,
    pub hint: &'static str,
}

#[derive(Template)]
#[template(path = "auth/onboarding.html")]
pub struct OnboardingPage {
    pub active: &'static str,
    pub first_name: &'static str,
    pub organisation_name: &'static str,
    pub minutes_left: usize,
    pub completed: usize,
    pub total: usize,
    pub percent: usize,
    pub steps: Vec<OnboardingStep>,
}


// the six setup steps, with the first two already done
fn build_steps() -> Vec<OnboardingStep> {
    let profile = OnboardingStep { number: 1, title: "Complete organisation profile", description: "Name, address, contact details and logo are saved.", status: "done", icon: "domain", action_label: "Edit details", action_icon: "arrow_forward", hint: "Done today" };
    let modules = OnboardingStep { number: 2, title: "Choose your modules", description: "Sales, customers, products and staff are switched on.", status: "done", icon: "tune", action_label: "Manage modules", action_icon: "tune", hint: "Done today" };
    let products = OnboardingStep { number: 3, title: "Add products and services", description: "Add what you sell, with prices and, if you track stock, opening quantities.", status: "current", icon: "category", action_label: "Add first product", action_icon: "add", hint: "Takes about 3 minutes" };
    let customers = OnboardingStep { number: 4, title: "Add customers", description: "Save your regular customers and any money they already owe you.", status: "todo", icon: "group", action_label: "Add customers", action_icon: "person_add", hint: "Opening balances are optional" };
    let staff = OnboardingStep { number: 5, title: "Add staff", description: "Record your staff, their job roles and how they are paid.", status: "todo", icon: "badge", action_label: "Add staff member", action_icon: "badge", hint: "Not everyone needs a login" };
    let invite = OnboardingStep { number: 6, title: "Invite your team", description: "Invite staff who need to sign in and choose what each person can do.", status: "todo", icon: "forward_to_inbox", action_label: "Invite colleagues", action_icon: "send", hint: "You can do this later" };

    vec![profile, modules, products, customers, staff, invite]
}

pub async fn sign_in_page() -> SignInPage {
    SignInPage
}

pub async fn register_page() -> RegisterPage {
    RegisterPage
}

pub async fn onboarding_page() -> OnboardingPage {
    let steps = build_steps();

    // count the done steps and work out the percentage
    let total = steps.len();
    let completed = steps.iter().filter(|step| step.status == "done").count();
    let percent = completed * 100 / total;

    let page = OnboardingPage {
        active: "onboarding",
        first_name: "Adaeze",
        organisation_name: "Ade Stores",
        minutes_left: 8,
        completed,
        total,
        percent,
        steps,
    };

    page
}

#[derive(Template)]
#[template(path = "auth/check_email.html")]
pub struct CheckEmailPage;

#[derive(Template)]
#[template(path = "auth/email_result.html")]
pub struct EmailResultPage {
    pub expired: bool,
}

pub async fn check_email_page() -> CheckEmailPage {
    CheckEmailPage
}

pub async fn verified_page() -> EmailResultPage {
    EmailResultPage { expired: false }
}

pub async fn expired_page() -> EmailResultPage {
    EmailResultPage { expired: true }
}

// mock registration: ask the person to check their email
pub async fn submit_register() -> Redirect {
    Redirect::to("/verify-email")
}

// mock account sign-in: go to the organisation list
pub async fn submit_account_sign_in() -> Redirect {
    Redirect::to("/organisations")
}

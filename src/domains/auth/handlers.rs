use askama_axum::Template;
use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
    Extension, Form,
};
use serde::Deserialize;
use axum_extra::extract::cookie::CookieJar;

use super::model::User;
use super::{service, session};
use crate::state::AppState;

#[derive(Template)]
#[template(path = "auth/sign_in.html")]
pub struct SignInPage {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct SignInForm {
    pub email: String,
    pub password: String,
    pub remember: Option<String>,
}

#[derive(Template)]
#[template(path = "auth/register.html")]
pub struct RegisterPage {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct RegisterForm {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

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
    SignInPage { error: None }
}

pub async fn register_page() -> RegisterPage {
    RegisterPage { error: None }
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
pub struct CheckEmailPage {
    pub email: String,
    pub sent: bool,
}

#[derive(Deserialize)]
pub struct CheckEmailQuery {
    pub email: Option<String>,
    pub sent: Option<String>,
}

#[derive(Template)]
#[template(path = "auth/email_result.html")]
pub struct EmailResultPage {
    pub expired: bool,
}

pub async fn check_email_page(Query(query): Query<CheckEmailQuery>) -> CheckEmailPage {
    CheckEmailPage {
        email: query.email.unwrap_or_default(),
        sent: query.sent.is_some(),
    }
}

pub async fn verified_page() -> EmailResultPage {
    EmailResultPage { expired: false }
}

pub async fn expired_page() -> EmailResultPage {
    EmailResultPage { expired: true }
}

pub async fn submit_register(
    State(state): State<AppState>,
    Form(form): Form<RegisterForm>,
) -> Response {
    if form.password != form.confirm_password {
        return RegisterPage {
            error: Some("The passwords do not match".to_string()),
        }
        .into_response();
    }

    match service::register_user(
        &state.db,
        &form.first_name,
        &form.last_name,
        &form.email,
        &form.password,
    )
    .await
    {
        Ok(user) => {
            if let Err(err) =
                service::send_verification_email(&state.db, &state.app_url, &user).await
            {
                eprintln!("send_verification_email failed: {err}");
            }
            let email = urlencoding::encode(&user.email);
            Redirect::to(&format!("/verify-email?email={email}")).into_response()
        }
        Err(err) => RegisterPage {
            error: Some(err.to_string()),
        }
        .into_response(),
    }
}

pub async fn submit_account_sign_in(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<SignInForm>,
) -> Response {
    let remember = form.remember.is_some();

    match service::login_user(&state.db, &form.email, &form.password, remember).await {
        Ok(token) => {
            let secure = state.app_url.starts_with("https://");
            let jar = jar.add(session::session_cookie(token, remember, secure));
            (jar, Redirect::to("/organisations")).into_response()
        }
        Err(err) => SignInPage {
            error: Some(err.to_string()),
        }
        .into_response(),
    }
}

#[derive(Deserialize)]
pub struct ConfirmQuery {
    pub token: Option<String>,
}

pub async fn confirm_email(
    State(state): State<AppState>,
    Query(query): Query<ConfirmQuery>,
) -> EmailResultPage {
    let verified = match query.token {
        Some(token) => service::verify_email(&state.db, &token)
            .await
            .unwrap_or_else(|err| {
                eprintln!("verify_email failed: {err}");
                false
            }),
        None => false,
    };

    EmailResultPage { expired: !verified }
}

#[derive(Deserialize)]
pub struct ResendForm {
    pub email: String,
}

pub async fn submit_resend(
    State(state): State<AppState>,
    Form(form): Form<ResendForm>,
) -> Redirect {
    if let Err(err) =
        service::resend_verification(&state.db, &state.app_url, &form.email).await
    {
        eprintln!("resend_verification failed: {err}");
    }

    let email = urlencoding::encode(form.email.trim());
    Redirect::to(&format!("/verify-email?email={email}&sent=1"))
}

pub async fn sign_out(
    State(state): State<AppState>,
    jar: CookieJar,
) -> (CookieJar, Redirect) {
    if let Some(cookie) = jar.get(session::COOKIE_NAME) {
        if let Err(err) = service::logout_user(&state.db, cookie.value()).await {
            eprintln!("logout_user failed: {err}");
        }
    }

    (
        jar.remove(session::removal_cookie()),
        Redirect::to("/sign-in"),
    )
}


#[derive(Template)]
#[template(path = "auth/forgot_password.html")]
pub struct ForgotPasswordPage {
    pub sent: bool,
}

#[derive(Deserialize)]
pub struct ForgotPasswordQuery {
    pub sent: Option<String>,
}

#[derive(Deserialize)]
pub struct ForgotPasswordForm {
    pub email: String,
}

pub async fn forgot_password_page(
    Query(query): Query<ForgotPasswordQuery>,
) -> ForgotPasswordPage {
    ForgotPasswordPage {
        sent: query.sent.is_some(),
    }
}

pub async fn submit_forgot_password(
    State(state): State<AppState>,
    Form(form): Form<ForgotPasswordForm>,
) -> Redirect {
    if let Err(err) =
        service::request_password_reset(&state.db, &state.app_url, &form.email).await
    {
        eprintln!("request_password_reset failed: {err}");
    }

    Redirect::to("/forgot-password?sent=1")
}


#[derive(Template)]
#[template(path = "auth/reset_password.html")]
pub struct ResetPasswordPage {
    pub token: String,
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct ResetPasswordForm {
    pub token: String,
    pub password: String,
    pub confirm_password: String,
}

pub async fn reset_password_page(
    Query(query): Query<ConfirmQuery>,
) -> ResetPasswordPage {
    ResetPasswordPage {
        token: query.token.unwrap_or_default(),
        error: None,
    }
}

pub async fn submit_reset_password(
    State(state): State<AppState>,
    Form(form): Form<ResetPasswordForm>,
) -> Response {
    if form.password != form.confirm_password {
        return ResetPasswordPage {
            token: form.token,
            error: Some("The passwords do not match".to_string()),
        }
        .into_response();
    }

    match service::reset_password(&state.db, &form.token, &form.password).await {
        Ok(()) => Redirect::to("/sign-in").into_response(),
        Err(err) => ResetPasswordPage {
            token: form.token,
            error: Some(err.to_string()),
        }
        .into_response(),
    }
}


#[derive(Template)]
#[template(path = "auth/profile.html")]
pub struct ProfilePage {
    pub active: &'static str,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone_number: String,
    pub saved: bool,
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct ProfileQuery {
    pub saved: Option<String>,
}

#[derive(Deserialize)]
pub struct ProfileForm {
    pub first_name: String,
    pub last_name: String,
    pub phone_number: String,
}

pub async fn profile_page(
    Extension(user): Extension<User>,
    Query(query): Query<ProfileQuery>,
) -> ProfilePage {
    ProfilePage {
        active: "profile",
        first_name: user.first_name,
        last_name: user.last_name,
        email: user.email,
        phone_number: user.phone_number.unwrap_or_default(),
        saved: query.saved.is_some(),
        error: None,
    }
}

pub async fn submit_profile(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Form(form): Form<ProfileForm>,
) -> Response {
    match service::update_user_profile(
        &state.db,
        user.user_id,
        &form.first_name,
        &form.last_name,
        &form.phone_number,
    )
    .await
    {
        Ok(()) => Redirect::to("/profile?saved=1").into_response(),
        Err(err) => ProfilePage {
            active: "profile",
            first_name: form.first_name,
            last_name: form.last_name,
            email: user.email,
            phone_number: form.phone_number,
            saved: false,
            error: Some(err.to_string()),
        }
        .into_response(),
    }
}

#[derive(Template)]
#[template(path = "auth/change_password.html")]
pub struct ChangePasswordPage {
    pub active: &'static str,
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct ChangePasswordForm {
    pub current_password: String,
    pub password: String,
    pub confirm_password: String,
}

pub async fn change_password_page() -> ChangePasswordPage {
    ChangePasswordPage { active: "profile", error: None }
}

pub async fn submit_change_password(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    jar: CookieJar,
    Form(form): Form<ChangePasswordForm>,
) -> Response {
    let error = if form.password != form.confirm_password {
        "The passwords do not match".to_string()
    } else {
        match service::change_password(&state.db, &user, &form.current_password, &form.password).await {
            Ok(token) => {
                let secure = state.app_url.starts_with("https://");
                let jar = jar.add(session::session_cookie(token, false, secure));
                return (jar, Redirect::to("/profile?saved=1")).into_response();
            }
            Err(err) => err.to_string(),
        }
    };

    ChangePasswordPage { active: "profile", error: Some(error) }.into_response()
}

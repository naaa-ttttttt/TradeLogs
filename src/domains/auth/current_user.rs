use super::model::User;

tokio::task_local! {
    // the signed-in user for the request being handled
    pub static CURRENT_USER: User;
}

pub fn full_name() -> String {
    CURRENT_USER
        .try_with(|user| format!("{} {}", user.first_name, user.last_name))
        .unwrap_or_default()
}

pub fn initials() -> String {
    CURRENT_USER
        .try_with(|user| {
            user.first_name
                .chars()
                .take(1)
                .chain(user.last_name.chars().take(1))
                .collect::<String>()
                .to_uppercase()
        })
        .unwrap_or_default()
}

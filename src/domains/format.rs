// src/domains/format.rs

// writes an amount in naira with thousand commas, for example 20000 becomes ₦20,000
pub fn naira(amount: u32) -> String {
    let digits = amount.to_string();
    let mut grouped = String::new();

    for (index, digit) in digits.chars().enumerate() {
        let digits_left = digits.len() - index;
        if index > 0 && digits_left % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    format!("₦{}", grouped)
}

// tailwind classes for a small coloured chip, the tone is success, warning, error, primary, info or neutral
pub fn chip_classes(tone: &str) -> &'static str {
    match tone {
        "success" => "bg-success/10 text-success",
        "warning" => "bg-accent-soft text-on-tertiary-fixed",
        "error" => "bg-error-container text-on-error-container",
        "primary" => "bg-primary-soft text-primary",
        "info" => "bg-info/10 text-info",
        _ => "bg-surface-container text-text-muted",
    }
}

// tailwind class for a small coloured dot, same tones as the chips
pub fn dot_class(tone: &str) -> &'static str {
    match tone {
        "success" => "bg-success",
        "warning" => "bg-warning",
        "error" => "bg-error",
        "primary" => "bg-primary-container",
        "info" => "bg-info",
        _ => "bg-text-muted",
    }
}

// tailwind class for coloured text, any other tone gets the normal text colour
pub fn text_class(tone: &str) -> &'static str {
    match tone {
        "success" => "text-success",
        "warning" => "text-warning",
        "error" => "text-error",
        "primary" => "text-primary",
        _ => "text-text",
    }
}

// the tone of a money status: cleared, pending or reversed
pub fn money_status_tone(status: &str) -> &'static str {
    match status {
        "pending" => "warning",
        "reversed" => "neutral",
        _ => "success",
    }
}

// the words for a money status
pub fn money_status_label(status: &str) -> &'static str {
    match status {
        "pending" => "Pending",
        "reversed" => "Reversed",
        _ => "Cleared",
    }
}

// writes part as a percentage of whole with one decimal, for example 1265000 of 4850000 becomes 26.1%
pub fn percent_text(part: u32, whole: u32) -> String {
    if whole == 0 {
        return "0.0%".to_string();
    }

    let percent = f64::from(part) * 100.0 / f64::from(whole);

    format!("{:.1}%", percent)
}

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

    format!("₦{}", grouped) // no semicolon
}

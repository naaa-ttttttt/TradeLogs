pub async fn send_email(to: &str, subject: &str, body: &str) {
    println!("\n========== EMAIL (development) ==========");
    println!("To: {to}");
    println!("Subject: {subject}");
    println!("-----------------------------------------");
    println!("{body}");
    println!("=========================================\n");
}

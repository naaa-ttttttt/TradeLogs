use askama_axum::Template;

pub struct ImportProblem {
    pub line: u32,
    pub kind: &'static str,
    pub name: &'static str,
    pub value: &'static str,
    pub reason: &'static str,
    pub action: &'static str,
    pub blocking: bool,
}

fn mock_problems() -> Vec<ImportProblem> {
    vec![
        ImportProblem { line: 14, kind: "Duplicate customer", name: "Ngozi Eze", value: "+234 801 234 5678", reason: "This phone number belongs to an existing customer", action: "Link to existing", blocking: false },
        ImportProblem { line: 29, kind: "Duplicate phone", name: "Babatunde Lawal", value: "+234 803 291 4482", reason: "The same number appears on row 4", action: "Merge with row 4", blocking: false },
        ImportProblem { line: 42, kind: "Invalid phone", name: "Chidi Okafor", value: "080-CALL-SHOP", reason: "This is not a valid phone number", action: "Correct number", blocking: true },
        ImportProblem { line: 71, kind: "Missing name", name: "(empty)", value: "+234 902 443 8819", reason: "Every customer needs a name", action: "Enter name", blocking: true },
        ImportProblem { line: 88, kind: "Invalid balance", name: "Folake Adeleke", value: "₦(30,000.00)", reason: "The opening balance is not a valid amount", action: "Set to ₦0.00", blocking: false },
    ]
}

#[derive(Template)]
#[template(path = "imports/index.html")]
pub struct ImportsTemplate {
    pub active: &'static str,
    pub file: &'static str,
    pub total: u32,
    pub ready: u32,
    pub problems: Vec<ImportProblem>,
}

pub async fn imports_page() -> ImportsTemplate {
    let problems = mock_problems();
    let total = 100;
    let ready = total - problems.len() as u32;

    ImportsTemplate {
        active: "imports",
        file: "Lagos_Wholesale_Clients_Nov.xlsx",
        total,
        ready,
        problems,
    }
}

use askama_axum::Template;

// the first letters of the first two words, for example Ngozi Eze becomes NE
fn initials_of(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

// writes a number with thousand commas, for example 1153 becomes 1,153
fn commas(value: u32) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();

    for (index, digit) in digits.chars().enumerate() {
        let digits_left = digits.len() - index;
        if index > 0 && digits_left % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    grouped
}

// ---------- forms list ----------

// one form in the list, tone is primary, accent, error or neutral
pub struct FormRow {
    pub name: &'static str,
    pub blurb: &'static str,
    pub tag: &'static str,
    pub category: &'static str,
    pub tone: &'static str,
    pub icon: &'static str,
    pub creator: &'static str,
    pub last_when: &'static str,
    pub link: &'static str,
    pub closed_note: &'static str,
    pub closed_on: &'static str,
    pub note: &'static str,
    pub open: bool,
    pub good: bool,
    pub responses: u32,
}

impl FormRow {
    // the word the status filter uses, open or closed
    pub fn status_key(&self) -> &'static str {
        if self.open {
            return "open";
        }

        "closed"
    }

    // the words inside the status chip, for example Closed (30 Nov)
    pub fn status_text(&self) -> String {
        if self.open {
            return "Open".to_string();
        }
        if self.closed_on.is_empty() {
            return "Closed".to_string();
        }

        format!("Closed ({})", self.closed_on)
    }

    // the creator's initials for the little avatar
    pub fn initials(&self) -> String {
        initials_of(self.creator)
    }

    // the response count written out, for example 184 responses
    pub fn responses_text(&self) -> String {
        format!("{} responses", self.responses)
    }

    // the label on the entries button, for example Entries (184)
    pub fn entries_text(&self) -> String {
        format!("Entries ({})", self.responses)
    }

    // the colours of the round icon box, by tone
    pub fn icon_classes(&self) -> &'static str {
        match self.tone {
            "primary" => "bg-primary-soft text-primary-container",
            "accent" => "bg-accent-soft text-on-tertiary-fixed-variant",
            "error" => "bg-error-container text-error",
            _ => "bg-surface-container-high text-text-muted",
        }
    }

    // the colours of the small tag next to the name, by tone
    pub fn tag_classes(&self) -> &'static str {
        match self.tone {
            "primary" => "bg-primary-soft text-primary-dark",
            "accent" => "bg-accent-soft text-on-tertiary-fixed-variant",
            _ => "bg-surface-container text-text-muted",
        }
    }
}

// the mock forms shown in the list
fn mock_forms() -> Vec<FormRow> {
    vec![
        FormRow { name: "Wholesale Customer Onboarding & KYC 2025", blurb: "Captures CAC registration, tax ID, warehouse location and credit guarantee", tag: "CRM", category: "crm", tone: "primary", icon: "badge", creator: "Ngozi Eze", last_when: "2 hours ago", link: "tradelogs.ng/f/ade-kyc", closed_note: "", closed_on: "", note: "14 new this week", open: true, good: true, responses: 184 },
        FormRow { name: "Storefront Walk-in Customer Quick Form", blurb: "Tablet-friendly counter intake for first-time retail buyers at checkout", tag: "Store POS", category: "crm", tone: "accent", icon: "storefront", creator: "Chinedu Eze", last_when: "Yesterday, 4:15 PM", link: "tradelogs.ng/f/walkin-reg", closed_note: "", closed_on: "", note: "38 today", open: true, good: true, responses: 512 },
        FormRow { name: "Supplier Damaged Goods Escalation", blurb: "Discrepancy reports linked to purchase orders and vendor credit notes", tag: "Logistics", category: "logistics", tone: "error", icon: "report_problem", creator: "Fatima Abubakar", last_when: "22 Nov 2025", link: "tradelogs.ng/f/dmg-goods", closed_note: "", closed_on: "", note: "3 pending review", open: true, good: false, responses: 19 },
        FormRow { name: "Staff November Overtime & Transport Claims", blurb: "Monthly claims locked before payroll processing", tag: "Payroll", category: "finance", tone: "neutral", icon: "payments", creator: "Ngozi Eze", last_when: "30 Nov 2025", link: "", closed_note: "Submissions closed", closed_on: "30 Nov", note: "All paid and reconciled", open: false, good: false, responses: 28 },
        FormRow { name: "Black Friday 2024 Bulk Order Pre-Order", blurb: "Campaign queue for high-volume distributor advance allocations", tag: "Promotion", category: "crm", tone: "neutral", icon: "shopping_bag", creator: "Blessing Okon", last_when: "15 Nov 2025", link: "", closed_note: "Campaign ended", closed_on: "", note: "₦14.2M invoiced", open: false, good: false, responses: 94 },
        FormRow { name: "Customer Satisfaction & Receipt Feedback Survey", blurb: "Sent by SMS link and a QR code printed on POS receipts", tag: "Feedback", category: "crm", tone: "accent", icon: "thumb_up", creator: "Adaeze Obi", last_when: "28 Nov 2025", link: "tradelogs.ng/f/feedback-pos", closed_note: "", closed_on: "", note: "4.8/5 average score", open: true, good: true, responses: 326 },
    ]
}

// the numbers in the four cards at the top of the forms page
pub struct FormsSummary {
    pub active: u32,
    pub total: u32,
    pub new_live: u32,
    pub submissions: u32,
    pub new_today: u32,
    pub crm_records: u32,
    pub completion: &'static str,
    pub average_time: &'static str,
}

impl FormsSummary {
    // the forms that are closed
    pub fn closed(&self) -> u32 {
        self.total - self.active
    }

    // the total submissions with commas, for example 1,153
    pub fn submissions_text(&self) -> String {
        commas(self.submissions)
    }

    // the customer records made from forms, with commas
    pub fn crm_text(&self) -> String {
        commas(self.crm_records)
    }
}

// works out the card numbers, the open and total counts come from the rows
fn summarise(rows: &[FormRow]) -> FormsSummary {
    FormsSummary {
        active: rows.iter().filter(|row| row.open).count() as u32,
        total: rows.len() as u32,
        new_live: 2,
        submissions: 1153,
        new_today: 52,
        crm_records: 696,
        completion: "91.4%",
        average_time: "1m 42s",
    }
}

// one ready-made form in the templates gallery, group is crm, inventory, finance or operations
pub struct TemplateCard {
    pub title: &'static str,
    pub group: &'static str,
    pub tag: &'static str,
    pub tag_icon: &'static str,
    pub icon: &'static str,
    pub blurb: &'static str,
    pub footnote: &'static str,
    pub footnote_icon: &'static str,
    pub preview: &'static str,
    pub fields: u32,
    pub popular: bool,
}

impl TemplateCard {
    // the field count written out, for example 8 fields
    pub fn fields_text(&self) -> String {
        format!("{} fields", self.fields)
    }
}

// the mock templates shown in the gallery
fn mock_templates() -> Vec<TemplateCard> {
    vec![
        TemplateCard { title: "Customer registration", group: "crm", tag: "Popular • CRM", tag_icon: "star", icon: "person_add", blurb: "Capture full names, phone numbers, WhatsApp, delivery addresses and default credit terms. Creates a record in Customers.", footnote: "1.2k uses across TradeLogs", footnote_icon: "verified", preview: "8 fields: Full legal name, Phone or WhatsApp, Delivery city and LGA, Business type, Default payment mode, Credit limit request, Tax number (optional), Photo ID.", fields: 8, popular: true },
        TemplateCard { title: "Supplier delivery inspection", group: "inventory", tag: "Inventory", tag_icon: "inventory", icon: "fact_check", blurb: "Log the condition of received stock, purchase order matching, damaged carton counts, seal checks and storekeeper sign-off.", footnote: "Connects to inventory and purchase orders", footnote_icon: "sync_alt", preview: "12 fields: PO number, Vendor name, Waybill number, Cartons arrived, Damaged count, Seal intact (yes or no), Batch numbers, Expiry dates, Receiver name, Temperature log, Photo evidence, Storekeeper signature.", fields: 12, popular: false },
        TemplateCard { title: "Daily till and cash reconciliation", group: "finance", tag: "Finance", tag_icon: "account_balance_wallet", icon: "point_of_sale", blurb: "End-of-day register closing with note breakdown, POS settlement slips, cash count and variance explanation.", footnote: "Exports to the daily ledger", footnote_icon: "receipt_long", preview: "9 fields: Shift, Cashier, Total physical cash, Note breakdown (₦1000, ₦500, ₦200), POS settled sum, Transfer confirmations, Difference (+ or −), Explanation notes, Supervisor PIN.", fields: 9, popular: false },
        TemplateCard { title: "Staff expense claim and incident form", group: "operations", tag: "Operations", tag_icon: "tune", icon: "receipt", blurb: "Field staff expense claims with receipt photos, fuel logs and warehouse incident reports.", footnote: "Routes to Adaeze Obi for PIN sign-off", footnote_icon: "approval", preview: "7 fields: Staff ID and department, Incident or trip date, Claim type, Amount (NGN), Receipt image upload, Description, Line manager approval.", fields: 7, popular: false },
    ]
}

// the forms list page
#[derive(Template)]
#[template(path = "forms/index.html")]
pub struct FormsTemplate {
    pub active: &'static str,
    pub summary: FormsSummary,
    pub forms: Vec<FormRow>,
    pub templates: Vec<TemplateCard>,
}

// shows the forms list
pub async fn forms_page() -> FormsTemplate {
    let forms = mock_forms();
    let summary = summarise(&forms);

    FormsTemplate {
        active: "forms",
        summary,
        forms,
        templates: mock_templates(),
    }
}

// ---------- submissions ----------

pub struct SubmissionRow {
    pub code: &'static str,
    pub sent_when: &'static str,
    pub name: &'static str,
    pub business: &'static str,
    pub phone: &'static str,
    pub staff: &'static str,
    pub duplicate: bool,
}

impl SubmissionRow {
    pub fn initials(&self) -> String {
        initials_of(self.name)
    }
}

fn mock_submissions() -> Vec<SubmissionRow> {
    vec![
        SubmissionRow { code: "#SUB-0982", sent_when: "14 mins ago", name: "Ngozi Eze", business: "Eze & Sons Trading", phone: "+234 801 234 5678", staff: "", duplicate: true },
        SubmissionRow { code: "#SUB-0981", sent_when: "45 mins ago", name: "Babatunde Lawal", business: "Lawal Provisions Stores", phone: "+234 802 345 6789", staff: "Chinedu", duplicate: false },
        SubmissionRow { code: "#SUB-0979", sent_when: "2 hours ago", name: "Amaka Okonkwo", business: "Divine Favour Ventures", phone: "+234 803 555 1204", staff: "", duplicate: false },
        SubmissionRow { code: "#SUB-0975", sent_when: "3 hours ago", name: "Ibrahim Danladi", business: "Danladi Grain Depot", phone: "+234 814 772 9012", staff: "Fatima", duplicate: false },
    ]
}

#[derive(Template)]
#[template(path = "forms/submissions.html")]
pub struct SubmissionsTemplate {
    pub active: &'static str,
    pub rows: Vec<SubmissionRow>,
}

pub async fn submissions_page() -> SubmissionsTemplate {
    SubmissionsTemplate {
        active: "forms",
        rows: mock_submissions(),
    }
}

// ---------- builder ----------

pub struct FormField {
    pub label: &'static str,
    pub kind: &'static str,
    pub required: bool,
}

fn mock_fields() -> Vec<FormField> {
    vec![
        FormField { label: "Business or trade name", kind: "Short text", required: true },
        FormField { label: "Contact person full name", kind: "Short text", required: true },
        FormField { label: "WhatsApp or phone", kind: "Phone", required: true },
        FormField { label: "Preferred payment cycle", kind: "Dropdown", required: true },
        FormField { label: "Monthly stock budget (₦)", kind: "Number", required: false },
        FormField { label: "Need delivery help?", kind: "Yes or no", required: false },
    ]
}

#[derive(Template)]
#[template(path = "forms/builder.html")]
pub struct BuilderTemplate {
    pub active: &'static str,
    pub title: &'static str,
    pub link: &'static str,
    pub kinds: Vec<&'static str>,
    pub fields: Vec<FormField>,
}

pub async fn builder_page() -> BuilderTemplate {
    BuilderTemplate {
        active: "forms",
        title: "Customer registration form",
        link: "tradelogs.ng/f/ade-kyc",
        kinds: vec!["Short text", "Long text", "Number", "Date", "Dropdown", "Yes or no", "File or image", "Phone"],
        fields: mock_fields(),
    }
}

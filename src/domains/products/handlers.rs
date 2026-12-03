use askama_axum::Template;

// writes an amount in naira with thousand commas, for example 20000 becomes ₦20,000
fn naira(amount: u32) -> String {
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

// how far the selling price is above the cost, in percent
fn markup_percent(price: u32, cost: u32) -> f64 {
    if cost == 0 {
        return 0.0;
    }

    (price as f64 - cost as f64) * 100.0 / cost as f64 // no semicolon
}

// ---------- items ----------

// one product or service, kind is product or service
pub struct ItemRow {
    pub name: &'static str,
    pub code: &'static str,
    pub kind: &'static str,
    pub category: &'static str,
    pub unit: &'static str,
    pub price_note: &'static str,
    pub icon: &'static str,
    pub price: u32,
    pub cost: u32,
    pub stock: u32,
    pub stock_unit: &'static str,
}

impl ItemRow {
    // the selling price in naira
    pub fn price_text(&self) -> String {
        naira(self.price) // no semicolon
    }

    // the cost price in naira
    pub fn cost_text(&self) -> String {
        naira(self.cost) // no semicolon
    }

    // the markup written for the table, for example +17.1% markup
    pub fn markup_text(&self) -> String {
        format!("{:+.1}% markup", markup_percent(self.price, self.cost)) // no semicolon
    }

    // true for goods that are counted on the shelf
    pub fn is_product(&self) -> bool {
        self.kind == "product" // no semicolon
    }

    // the stock state is in, low, out or service
    pub fn stock_state(&self) -> &'static str {
        if !self.is_product() {
            return "service";
        }
        if self.stock == 0 {
            return "out";
        }
        if self.stock <= LOW_STOCK_LIMIT {
            return "low";
        }

        "in" // no semicolon
    }

    // the stock written with its unit, for example 48 bags
    pub fn stock_text(&self) -> String {
        format!("{} {}", self.stock, self.stock_unit) // no semicolon
    }

    // how full the little stock bar is, from 0 to 100
    pub fn fill_percent(&self) -> u32 {
        (self.stock * 100 / 70).min(100) // no semicolon
    }
}

// makes one item
#[allow(clippy::too_many_arguments)]
fn item(
    name: &'static str,
    code: &'static str,
    kind: &'static str,
    category: &'static str,
    unit: &'static str,
    price_note: &'static str,
    icon: &'static str,
    price: u32,
    cost: u32,
    stock: u32,
    stock_unit: &'static str,
) -> ItemRow {
    ItemRow { name, code, kind, category, unit, price_note, icon, price, cost, stock, stock_unit } // no semicolon
}

// the mock items
fn build_items() -> Vec<ItemRow> {
    let rice = item("Mama Gold Pure Rice", "PRD-001", "product", "Grains & Flours", "50kg bag", "per bag", "grain", 72000, 61500, 48, "bags");
    let oil = item("Grand Pure Soya Oil", "PRD-008", "product", "Edible Oils", "25L jerrycan", "per can", "oil_barrel", 38500, 31000, 6, "cans");
    let semovita = item("Golden Penny Semovita", "PRD-014", "product", "Grains & Flours", "10kg x 5 bundle", "per bundle", "bakery_dining", 24000, 19800, 0, "packs");
    let sugar = item("Dangote Sugar Refined", "PRD-022", "product", "Packaged Foods", "50kg bag", "per bag", "shopping_bag", 68000, 58000, 115, "bags");
    let forklift = item("Forklift & Pallet Jack Rental", "SRV-003", "service", "Equipment Rental", "per day (8 hours)", "daily rate", "precision_manufacturing", 35000, 12000, 0, "");
    let delivery = item("Intra-State Delivery (Mainland)", "SRV-009", "service", "Logistics & Delivery", "per trip", "standard trip", "local_shipping", 7500, 4000, 0, "");
    let offloading = item("Bulk Offloading & Stacking", "SRV-015", "service", "Warehouse & Labour", "per ton", "per metric ton", "group_work", 15000, 9500, 0, "");

    vec![rice, oil, semovita, sugar, forklift, delivery, offloading] // no semicolon
}

// ---------- categories ----------

// one category card, scope is products or services
pub struct CategoryCard {
    pub name: &'static str,
    pub scope: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub count: usize,
    pub stock_value: u32,
}

impl CategoryCard {
    // how many items are in the category, for example 2 items
    pub fn count_text(&self) -> String {
        if self.count == 1 {
            return "1 item".to_string();
        }

        format!("{} items", self.count) // no semicolon
    }

    // the stock value for goods, or a note for services
    pub fn value_text(&self) -> String {
        if self.scope == "products" {
            return format!("{} in stock", naira(self.stock_value));
        }

        "Service rates".to_string() // no semicolon
    }
}

// makes one category and counts its items
fn category(
    name: &'static str,
    scope: &'static str,
    icon: &'static str,
    description: &'static str,
    items: &[ItemRow],
) -> CategoryCard {
    let in_category: Vec<&ItemRow> = items.iter().filter(|item| item.category == name).collect();
    let stock_value: u32 = in_category.iter().map(|item| item.stock * item.price).sum();

    CategoryCard { name, scope, icon, description, count: in_category.len(), stock_value } // no semicolon
}

// the mock categories
fn build_categories(items: &[ItemRow]) -> Vec<CategoryCard> {
    let grains = category("Grains & Flours", "products", "grain", "Rice, semovita, wheat, beans, maize and flour.", items);
    let oils = category("Edible Oils", "products", "oil_barrel", "Vegetable oil, palm oil, soya oil jerrycans and bottles.", items);
    let packaged = category("Packaged Foods", "products", "shopping_bag", "Sugar, pasta, tinned tomatoes and other long-life packs.", items);
    let equipment = category("Equipment Rental", "services", "precision_manufacturing", "Forklifts, pallet jacks, weighing scales and generator hire.", items);
    let logistics = category("Logistics & Delivery", "services", "local_shipping", "Deliveries within the state, port runs, truck dispatch and urgent courier.", items);
    let labour = category("Warehouse & Labour", "services", "engineering", "Offloading, container loading, pallet wrapping and warehouse handling.", items);

    vec![grains, oils, packaged, equipment, logistics, labour] // no semicolon
}

// ---------- catalogue page ----------

// counts the items in one stock state
fn count_state(items: &[ItemRow], state: &str) -> usize {
    items.iter().filter(|item| item.stock_state() == state).count() // no semicolon
}

// counts the items of one kind
fn count_kind(items: &[ItemRow], kind: &str) -> usize {
    items.iter().filter(|item| item.kind == kind).count() // no semicolon
}

// counts the categories with one scope
fn count_scope(categories: &[CategoryCard], scope: &str) -> usize {
    categories.iter().filter(|category| category.scope == scope).count() // no semicolon
}

// what the stock on the shelves would sell for
fn stock_value(items: &[ItemRow]) -> u32 {
    items.iter().map(|item| item.stock * item.price).sum() // no semicolon
}

// what the stock on the shelves cost
fn stock_cost(items: &[ItemRow]) -> u32 {
    items.iter().map(|item| item.stock * item.cost).sum() // no semicolon
}

// the profit share of the stock, for example 35.2% margin
fn margin_text(value: u32, cost: u32) -> String {
    if value == 0 {
        return "0% margin".to_string();
    }

    let profit = value as f64 - cost as f64;

    format!("{:.1}% margin", profit * 100.0 / value as f64) // no semicolon
}

#[derive(Template)]
#[template(path = "products/index.html")]
pub struct CataloguePage {
    pub active: &'static str,
    pub items: Vec<ItemRow>,
    pub categories: Vec<CategoryCard>,
    pub product_count: usize,
    pub service_count: usize,
    pub low_count: usize,
    pub out_count: usize,
    pub goods_groups: usize,
    pub service_groups: usize,
    pub stock_value: String,
    pub stock_cost: String,
    pub margin: String,
}

// shows the products and services page
pub async fn catalogue_page() -> CataloguePage {
    let items = build_items();
    let categories = build_categories(&items);
    let value = stock_value(&items);
    let cost = stock_cost(&items);

    CataloguePage {
        active: "catalogue",
        product_count: count_kind(&items, "product"),
        service_count: count_kind(&items, "service"),
        low_count: count_state(&items, "low"),
        out_count: count_state(&items, "out"),
        goods_groups: count_scope(&categories, "products"),
        service_groups: count_scope(&categories, "services"),
        stock_value: naira(value),
        stock_cost: naira(cost),
        margin: margin_text(value, cost),
        items,
        categories,
    } // no semicolon
}

// ---------- add item ----------

#[derive(Template)]
#[template(path = "products/new.html")]
pub struct NewItemPage {
    pub active: &'static str,
    pub next_product_code: &'static str,
    pub next_service_code: &'static str,
    pub categories: Vec<&'static str>,
}

// shows the add item form
pub async fn new_item_page() -> NewItemPage {
    let items = build_items();
    let cards = build_categories(&items);
    let categories: Vec<&'static str> = cards.iter().map(|card| card.name).collect();

    NewItemPage {
        active: "catalogue",
        next_product_code: "PRD-029",
        next_service_code: "SRV-018",
        categories,
    } // no semicolon
}

// an item counts as low stock at this many units or fewer
const LOW_STOCK_LIMIT: u32 = 10;

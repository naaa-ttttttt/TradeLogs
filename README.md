# TradeLogs

A configurable, multi-tenant, web-based business management and record-keeping platform. One platform hosts many independent organisations. Each organisation has a private workspace for its customers, staff, sales, stock, money, forms and records.

This repository holds the visual prototype of the web app. It uses mock data only. There is no database, no sign-in logic and no payment or SMS integration yet.

## Status

- Phase: static visual prototype with mock data.
- Backend decisions (database, sign-in method, hosting, SMS provider, Paystack, permission model) are not made. They belong to the High-Level Design, which starts after the product requirements document (PRD v0.2) is approved.
- Web only. Currency is naira. Times are West Africa Time.

## Stack

- Rust (edition 2024), Axum, Tokio
- Askama 0.12 templates (with-axum feature, askama_axum 0.4)
- tower-http ServeDir serves the static folder at /static
- Tailwind CSS from the CDN while prototyping (to be compiled before launch)
- Small plain JavaScript files for behaviour. HTMX is not used yet.

## Run it

From the project root:

    cargo run

Then open http://127.0.0.1:3000/dashboard in a browser.

## Pages

| Page | URL | Module |
|---|---|---|
| Dashboard | /dashboard | dashboard |
| Sign in | /sign-in | auth |
| Register | /register | auth |
| Onboarding checklist | /onboarding | auth |
| Organisation settings | /settings | settings |
| Modules | /settings/modules | modules |
| Users and invitations | /settings/users | access |
| Edit permissions | /settings/users/permissions | access |
| Approvals inbox | /approvals | approvals |
| Audit log | /audit-log | audit |

## Project layout

    src/main.rs                    joins the module routes and serves /static
    src/domains/mod.rs             lists the modules
    src/domains/<module>/mod.rs    pub mod handlers; pub mod routes;
    src/domains/<module>/handlers.rs   page structs, mock data builders, handlers
    src/domains/<module>/routes.rs     routes() returning a Router
    templates/base.html            page frame with sidebar, header and phone drawer
    templates/base_auth.html       frame without sidebar (sign-in, register)
    templates/partials/            head, sidebar, header, theme menu
    templates/<module>/            one folder of page templates per module
    static/css/theme.css           colours as CSS variables (light and dark)
    static/js/                     theme, shell, and one file per page behaviour

Planned modules: dashboard, auth, settings, customers, staff, catalogue, inventory, sales, finance, payroll, forms, imports, reports, audit, platform.

## Theme

Three choices: light, dark and system. The choice is saved in localStorage under the key tradelogs-theme. All colours are CSS variables in static/css/theme.css, mapped to Tailwind colour names in templates/partials/head.html, so pages use no dark: classes.

## Layout breakpoints

- 1200px and above: full 260px sidebar
- 768px to 1199px: 72px icon rail
- below 768px: off-canvas drawer, tables become stacked cards, tap targets at least 44px

## Adding a page

1. Add a template in templates/<module>/ that extends base.html and fills the content block.
2. Add the page struct and handler in src/domains/<module>/handlers.rs. The struct needs an active field so the sidebar can highlight its item.
3. Add the route in routes.rs. For a new module, also add pub mod <name>; to src/domains/mod.rs, a mod.rs in the module folder, and a .merge line in src/main.rs.
4. Link it in the sidebar by replacing the # href.
5. Run it, check phone, tablet and desktop widths in all three themes, and commit it with its own message.

## Code style

- Small single-purpose functions with descriptive names
- Named intermediate variables
- Short plain lowercase comments above functions
- Tail expressions have no semicolon
- No Debug derive on structs that hold passwords
- Each feature is built in four layers: repo (database only), service (rules), handler (HTTP in and out), routes
- No hardcoded values in finished features. Real data comes from the database.

## Known gaps (on purpose)

- Register step 1 (your details) has no page yet.
- No form validation, error banners or password checks. These come with the backend.
- Sidebar links for modules that do not exist yet point to #.
- Approvals count and the notification dot in the header are mock.
- On the approvals page, the side panel always shows the same salary change.
- On the users page, every Edit link opens the same permissions page.
- The "What this person can do" text on the permissions page does not follow the switches.
- Audit log filters and paging are visual only.
- Returns, refunds and health records screens are not designed on purpose (open questions Q-27 and Q-44).

## Open decisions

Recorded in the PRD as numbered open questions. The blocking ones are Q-11 (Paystack funding, eligibility and fees), Q-26 (permission model), Q-39 (sign-in and invitations), Q-06 (supported pay arrangements) and Q-44 (health scope).

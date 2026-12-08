# TradeLogs

Business management and record keeping for small businesses.

TradeLogs is a multi-tenant web platform. Each organisation gets a private workspace for its customers, staff, sales, stock, money, forms and records. It is built first for small businesses in Nigeria, using naira and West Africa Time.

> Status: in development. This document describes the product as planned. The interface currently runs on sample data.

## Features

| Module | Purpose |
|---|---|
| Organisation | Business profile, settings and enabled modules |
| Customers | Customer records, debts and repayment reminders |
| Staff | Staff records and job roles |
| Products and services | One catalogue for everything the business sells |
| Inventory | Stock levels, movements and adjustments (optional) |
| Sales | Point of sale, receipts and sales history |
| Finance | Income, expenses and reversals |
| Payroll | Pay arrangements and payroll runs, with payment through Paystack |
| Customer forms | Shareable forms with review before records are created |
| Imports | Bring in existing records from spreadsheets |
| Dashboard and reports | Summaries of sales, money, stock and activity |
| Users and permissions | Invitations and access control |
| Audit | A record of important actions |

## Principles

- Each organisation's data is private to that organisation.
- Platform administrators have no unrestricted or unrecorded access to it.
- Businesses use only the modules they need.
- Screens work on phone, tablet and desktop.

## Technology

- Rust (edition 2024) with Axum and Tokio
- Askama server-rendered templates
- Tailwind CSS (from the CDN during development, compiled before launch)
- Plain JavaScript for interface behaviour

The database, sign-in method, hosting and SMS provider are not yet decided.

## Getting started

You need a Rust toolchain that supports edition 2024 (1.85 or newer).

    cargo run

Open http://127.0.0.1:3000/dashboard.

## Project structure

    src/main.rs            joins module routes and serves static files
    src/domains/<module>/  handlers and routes for each module
    templates/             page layouts, partials and module pages
    static/css/theme.css   light and dark colour variables
    static/js/             theme, navigation and page behaviour

## Development

- Each feature has four layers: repo (database), service (rules), handler (HTTP) and routes.
- Functions are small, with descriptive names.
- Finished features use real data, never hardcoded values.
- Check phone, tablet and desktop widths in all themes before committing.
- Commit messages follow the Conventional Commits format.

## Open decisions

Tracked as numbered questions in the product requirements document. The main ones cover payroll funding through Paystack, the permission model, sign-in and invitations, supported pay arrangements and the scope of health records.

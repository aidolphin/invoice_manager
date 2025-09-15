# Invoice Management System

A practical command-line application built in Rust for managing customer invoices. Perfect for freelancers, consultants, and small businesses.

## Features

- 👥 Customer management (add, list, store contact info)
- 📄 Invoice creation and management
- 📦 Line item tracking (products/services, quantities, prices)
- 💰 Automatic tax calculation
- 💾 JSON file storage (no database required)
- 📊 Invoice reporting and summaries

## Installation

1. Make sure you have Rust installed: https://rustup.rs/
2. Clone this repository
3. Run: `cargo build --release`

## Usage

### Add a Customer
```bash
cargo run -- add-customer --name "John Doe" --email "john@example.com" --phone "555-1234"
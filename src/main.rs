// Main entry point for the invoice management system
// Handles command-line argument parsing and delegates to appropriate handlers

use clap::{Parser, Subcommand};
use anyhow::Result;

mod models;
mod services;
mod cli;

use cli::commands::*;

#[derive(Parser)]
#[command(name = "invoice_manager")]
#[command(about = "A simple invoice management system for small businesses")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new customer to the system
    AddCustomer {
        /// Customer's full name
        #[arg(short, long)]
        name: String,
        /// Customer's email address
        #[arg(short, long)]
        email: String,
        /// Customer's phone number (optional)
        #[arg(short, long)]
        phone: Option<String>,
    },
    /// List all customers in the system
    ListCustomers,
    /// Create a new invoice for a customer
    CreateInvoice {
        /// Customer ID (use list-customers to find)
        #[arg(short, long)]
        customer_id: String,
        /// Invoice description
        #[arg(short, long)]
        description: String,
    },
    /// Add line items to an existing invoice
    AddLineItem {
        /// Invoice ID
        #[arg(short, long)]
        invoice_id: String,
        /// Item description
        #[arg(short, long)]
        description: String,
        /// Quantity of items
        #[arg(short, long)]
        quantity: f64,
        /// Price per unit
        #[arg(short, long)]
        price: f64,
    },
    /// List all invoices, optionally filtered by customer
    ListInvoices {
        /// Filter by customer ID (optional)
        #[arg(short, long)]
        customer_id: Option<String>,
    },
    /// Generate a detailed invoice report
    GenerateReport {
        /// Invoice ID to generate report for
        #[arg(short, long)]
        invoice_id: String,
    },
}

fn main() -> Result<()> {
    // Parse command line arguments
    let cli = Cli::parse();

    // Execute the appropriate command
    match cli.command {
        Commands::AddCustomer { name, email, phone } => {
            add_customer_command(name, email, phone)?;
        }
        Commands::ListCustomers => {
            list_customers_command()?;
        }
        Commands::CreateInvoice { customer_id, description } => {
            create_invoice_command(customer_id, description)?;
        }
        Commands::AddLineItem { invoice_id, description, quantity, price } => {
            add_line_item_command(invoice_id, description, quantity, price)?;
        }
        Commands::ListInvoices { customer_id } => {
            list_invoices_command(customer_id)?;
        }
        Commands::GenerateReport { invoice_id } => {
            generate_report_command(invoice_id)?;
        }
    }

    Ok(())
}
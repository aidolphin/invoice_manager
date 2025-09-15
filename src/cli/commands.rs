// Command implementations for the CLI
// Each function handles a specific command from the user


use anyhow::{anyhow, Result};
use uuid::Uuid;
use std::str::FromStr;

use crate::services::{CustomerService, InvoiceService};

/// Add a new customer to the system
pub fn add_customer_command(name: String, email: String, phone: Option<String>) -> Result<()> {
    let mut customer_service = CustomerService::new()?;
    
    // Check if customer already exists with this email
    if customer_service.find_by_email(&email).is_some() {
        return Err(anyhow!("Customer with email '{}' already exists", email));
    }
    
    let customer_id = customer_service.add_customer(name.clone(), email.clone(), phone)?;
    
    println!("✅ Successfully added customer: {} ({})", name, customer_id);
    Ok(())
}

/// List all customers in the system
pub fn list_customers_command() -> Result<()> {
    let customer_service = CustomerService::new()?;
    let customers = customer_service.get_all_customers();

    if customers.is_empty() {
        println!("No customers found. Add some customers first!");
        return Ok(());
    }

    println!("\n📋 All Customers:");
    println!("{:-<80}", "");

    for customer in &customers {
        println!("ID: {}", customer.id);
        println!("Name: {}", customer.name);
        println!("Email: {}", customer.email);
        if let Some(phone) = &customer.phone {
            println!("Phone: {}", phone);
        }
        println!("Added: {}", customer.created_at.format("%Y-%m-%d %H:%M"));
        println!("{:-<80}", "");
    }

    println!("Total customers: {}", customers.len());
    Ok(())
}

/// Create a new invoice for a customer
pub fn create_invoice_command(customer_id: String, description: String) -> Result<()> {
    let customer_service = CustomerService::new()?;
    let mut invoice_service = InvoiceService::new()?;
    
    // Parse and validate customer ID
    let customer_uuid = Uuid::from_str(&customer_id)
        .map_err(|_| anyhow!("Invalid customer ID format"))?;
    
    // Verify customer exists
    let customer = customer_service.get_customer(&customer_uuid)
        .ok_or_else(|| anyhow!("Customer not found with ID: {}", customer_id))?;
    
    let invoice_id = invoice_service.create_invoice(customer_uuid, description.clone())?;
    
    println!("✅ Successfully created invoice for {}", customer.display_name());
    println!("📄 Invoice ID: {}", invoice_id);
    println!("💡 Use 'add-line-item' command to add items to this invoice");
    Ok(())
}

/// Add a line item to an existing invoice
pub fn add_line_item_command(
    invoice_id: String, 
    description: String, 
    quantity: f64, 
    price: f64
) -> Result<()> {
    let mut invoice_service = InvoiceService::new()?;
    
    // Parse and validate invoice ID
    let invoice_uuid = Uuid::from_str(&invoice_id)
        .map_err(|_| anyhow!("Invalid invoice ID format"))?;
    
    // Validate input values
    if quantity <= 0.0 {
        return Err(anyhow!("Quantity must be greater than 0"));
    }
    if price < 0.0 {
        return Err(anyhow!("Price cannot be negative"));
    }
    
    invoice_service.add_line_item(&invoice_uuid, description.clone(), quantity, price)?;
    
    let total_item_cost = quantity * price;
    println!("✅ Added line item to invoice {}", &invoice_id[..8]);
    println!("📦 {} x {} @ ${:.2} = ${:.2}", description, quantity, price, total_item_cost);
    Ok(())
}

/// List all invoices, optionally filtered by customer
pub fn list_invoices_command(customer_id: Option<String>) -> Result<()> {
    let customer_service = CustomerService::new()?;
    let invoice_service = InvoiceService::new()?;

    // Parse customer ID if provided
    let customer_uuid = if let Some(id) = customer_id {
        let uuid = Uuid::from_str(&id)
            .map_err(|_| anyhow!("Invalid customer ID format"))?;
        Some(uuid)
    } else {
        None
    };

    let invoices = invoice_service.get_invoices(customer_uuid.as_ref());

    if invoices.is_empty() {
        println!("No invoices found.");
        return Ok(());
    }

    println!("\n📋 Invoices:");
    println!("{:-<100}", "");

    let mut total_amount = 0.0;
    let mut paid_amount = 0.0;

    for invoice in &invoices {
        // Get customer info
        let customer = customer_service.get_customer(&invoice.customer_id)
            .map(|c| c.display_name())
            .unwrap_or_else(|| "Unknown Customer".to_string());

        println!("Invoice ID: {}", invoice.id);
        println!("Customer: {}", customer);
        println!("Description: {}", invoice.description);
        println!("Created: {}", invoice.created_at.format("%Y-%m-%d %H:%M"));
        println!("Items: {}", invoice.line_items.len());
        println!("Subtotal: ${:.2}", invoice.subtotal());
        println!("Tax ({:.1}%): ${:.2}", invoice.tax_rate, invoice.tax_amount());
        println!("Total: ${:.2}", invoice.total());
        println!("Status: {}", if invoice.is_paid { "✅ PAID" } else { "❌ UNPAID" });
        println!("{:-<100}", "");

        total_amount += invoice.total();
        if invoice.is_paid {
            paid_amount += invoice.total();
        }
    }

    println!("Summary:");
    println!("Total Invoices: {}", invoices.len());
    println!("Total Amount: ${:.2}", total_amount);
    println!("Paid Amount: ${:.2}", paid_amount);
    println!("Outstanding: ${:.2}", total_amount - paid_amount);

    Ok(())
}

/// Generate a detailed report for a specific invoice
pub fn generate_report_command(invoice_id: String) -> Result<()> {
    let customer_service = CustomerService::new()?;
    let invoice_service = InvoiceService::new()?;
    
    // Parse and validate invoice ID
    let invoice_uuid = Uuid::from_str(&invoice_id)
        .map_err(|_| anyhow!("Invalid invoice ID format"))?;
    
    let invoice = invoice_service.get_invoice(&invoice_uuid)
        .ok_or_else(|| anyhow!("Invoice not found with ID: {}", invoice_id))?;
    
    let customer = customer_service.get_customer(&invoice.customer_id)
        .ok_or_else(|| anyhow!("Customer not found for this invoice"))?;
    
    // Generate formatted invoice report
    println!("\n{}", "═".repeat(80));
    println!("                           INVOICE REPORT");
    println!("{}", "═".repeat(80));
    println!();

    println!("Invoice ID: {}", invoice.id);
    println!("Date: {}", invoice.created_at.format("%B %d, %Y"));
    println!("Status: {}", if invoice.is_paid { "PAID" } else { "UNPAID" });
    println!();

    println!("BILL TO:");
    println!("  {}", customer.name);
    println!("  {}", customer.email);
    if let Some(phone) = &customer.phone {
        println!("  {}", phone);
    }
    println!();

    println!("DESCRIPTION:");
    println!("  {}", invoice.description);
    println!();

    if invoice.line_items.is_empty() {
        println!("⚠️  No line items added to this invoice yet.");
        println!("   Use 'add-line-item' command to add items.");
    } else {
        println!("LINE ITEMS:");
        println!("{:-<80}", "");

        for item in &invoice.line_items {
            println!("{}", item.format_for_display());
        }

        println!("{:-<80}", "");
        println!("Subtotal: ${:.2}", invoice.subtotal());
        println!("Tax ({:.1}%): ${:.2}", invoice.tax_rate, invoice.tax_amount());
        println!("TOTAL: ${:.2}", invoice.total());
    }

    println!();
    println!("{}", "═".repeat(80));

    Ok(())
}
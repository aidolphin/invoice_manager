// Invoice business logic service
// Handles all invoice-related operations

use anyhow::{anyhow, Result};
use uuid::Uuid;
use std::collections::HashMap;

use crate::models::{Invoice, LineItem};
use crate::services::FileService;

const INVOICES_FILE: &str = "data/invoices.json";

pub struct InvoiceService {
    /// In-memory storage of invoices, keyed by ID
    invoices: HashMap<Uuid, Invoice>,
}

impl InvoiceService {
    /// Create a new invoice service and load existing data
    pub fn new() -> Result<Self> {
        let invoices: Vec<Invoice> = FileService::load_from_json(INVOICES_FILE)?;
        
        // Convert vector to HashMap for faster lookups
        let invoices_map = invoices.into_iter()
            .map(|invoice| (invoice.id, invoice))
            .collect();

        Ok(Self {
            invoices: invoices_map,
        })
    }

    /// Create a new invoice
    pub fn create_invoice(&mut self, customer_id: Uuid, description: String) -> Result<Uuid> {
        let invoice = Invoice::new(customer_id, description);
        let invoice_id = invoice.id;
        
        self.invoices.insert(invoice_id, invoice);
        self.save()?;
        
        Ok(invoice_id)
    }

    /// Add a line item to an existing invoice
    pub fn add_line_item(
        &mut self, 
        invoice_id: &Uuid, 
        description: String, 
        quantity: f64, 
        price: f64
    ) -> Result<()> {
        let invoice = self.invoices.get_mut(invoice_id)
            .ok_or_else(|| anyhow!("Invoice not found with ID: {}", invoice_id))?;

        let line_item = LineItem::new(description, quantity, price);
        invoice.add_line_item(line_item);
        
        self.save()?;
        Ok(())
    }

    /// Get an invoice by ID
    pub fn get_invoice(&self, id: &Uuid) -> Option<&Invoice> {
        self.invoices.get(id)
    }

    /// Get all invoices, optionally filtered by customer
    pub fn get_invoices(&self, customer_id: Option<&Uuid>) -> Vec<&Invoice> {
        match customer_id {
            Some(id) => {
                self.invoices.values()
                    .filter(|invoice| invoice.customer_id == *id)
                    .collect()
            }
            None => self.invoices.values().collect()
        }
    }

    /// Mark an invoice as paid
    pub fn mark_invoice_paid(&mut self, invoice_id: &Uuid) -> Result<()> {
        let invoice = self.invoices.get_mut(invoice_id)
            .ok_or_else(|| anyhow!("Invoice not found with ID: {}", invoice_id))?;

        invoice.mark_paid();
        self.save()?;
        Ok(())
    }

    /// Get total revenue (sum of all paid invoices)
    pub fn total_revenue(&self) -> f64 {
        self.invoices.values()
            .filter(|invoice| invoice.is_paid)
            .map(|invoice| invoice.total())
            .sum()
    }

    /// Get total outstanding (sum of all unpaid invoices)
    pub fn total_outstanding(&self) -> f64 {
        self.invoices.values()
            .filter(|invoice| !invoice.is_paid)
            .map(|invoice| invoice.total())
            .sum()
    }

    /// Save current invoice data to file
    fn save(&self) -> Result<()> {
        let invoices: Vec<&Invoice> = self.invoices.values().collect();
        FileService::save_to_json(&invoices, INVOICES_FILE)
    }

    /// Get the total number of invoices
    pub fn count(&self) -> usize {
        self.invoices.len()
    }
}
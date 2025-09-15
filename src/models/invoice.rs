// Invoice data model
// Represents a complete invoice with customer info and line items

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::models::LineItem;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    /// Unique identifier for this invoice
    pub id: Uuid,
    /// ID of the customer this invoice belongs to
    pub customer_id: Uuid,
    /// Brief description of what this invoice is for
    pub description: String,
    /// All items/services on this invoice
    pub line_items: Vec<LineItem>,
    /// Tax rate as a percentage (e.g., 8.5 for 8.5%)
    pub tax_rate: f64,
    /// When this invoice was created
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Whether this invoice has been paid
    pub is_paid: bool,
}

impl Invoice {
    /// Create a new invoice with generated ID and current timestamp
    pub fn new(customer_id: Uuid, description: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            description,
            line_items: Vec::new(),
            tax_rate: 8.5, // Default tax rate - adjust for your location
            created_at: chrono::Utc::now(),
            is_paid: false,
        }
    }

    /// Add a line item to this invoice
    pub fn add_line_item(&mut self, item: LineItem) {
        self.line_items.push(item);
    }

    /// Calculate subtotal (before tax)
    pub fn subtotal(&self) -> f64 {
        self.line_items.iter().map(|item| item.total()).sum()
    }

    /// Calculate tax amount
    pub fn tax_amount(&self) -> f64 {
        self.subtotal() * (self.tax_rate / 100.0)
    }

    /// Calculate total amount including tax
    pub fn total(&self) -> f64 {
        self.subtotal() + self.tax_amount()
    }

    /// Mark this invoice as paid
    pub fn mark_paid(&mut self) {
        self.is_paid = true;
    }

    /// Get a short display string for this invoice
    pub fn display_summary(&self) -> String {
        format!(
            "Invoice {} - {} - ${:.2} ({})",
            &self.id.to_string()[..8],
            self.description,
            self.total(),
            if self.is_paid { "PAID" } else { "UNPAID" }
        )
    }
}
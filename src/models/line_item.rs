// Line item data model
// Represents individual items/services on an invoice

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineItem {
    /// Description of the product or service
    pub description: String,
    /// Number of units (can be fractional for hours, etc.)
    pub quantity: f64,
    /// Price per unit in dollars
    pub price_per_unit: f64,
}

impl LineItem {
    /// Create a new line item
    pub fn new(description: String, quantity: f64, price_per_unit: f64) -> Self {
        Self {
            description,
            quantity,
            price_per_unit,
        }
    }

    /// Calculate the total cost for this line item
    pub fn total(&self) -> f64 {
        self.quantity * self.price_per_unit
    }

    /// Format this line item for display in reports
    pub fn format_for_display(&self) -> String {
        format!(
            "{} x {} @ ${:.2} = ${:.2}",
            self.description,
            self.quantity,
            self.price_per_unit,
            self.total()
        )
    }
}
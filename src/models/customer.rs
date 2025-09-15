// Customer data model
// Represents a business customer with contact information

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    /// Unique identifier for the customer
    pub id: Uuid,
    /// Customer's full name or business name
    pub name: String,
    /// Primary email address for invoices
    pub email: String,
    /// Optional phone number
    pub phone: Option<String>,
    /// When this customer was first added to the system
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Customer {
    /// Create a new customer with generated ID and current timestamp
    pub fn new(name: String, email: String, phone: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            email,
            phone,
            created_at: chrono::Utc::now(),
        }
    }

    /// Get a display-friendly string for this customer
    pub fn display_name(&self) -> String {
        format!("{} ({})", self.name, self.email)
    }
}
// Module declarations for all data models
// This allows other parts of the app to import models easily

pub mod customer;
pub mod invoice;
pub mod line_item;

// Re-export the main structs for easier importing
pub use customer::Customer;
pub use invoice::Invoice;
pub use line_item::LineItem;
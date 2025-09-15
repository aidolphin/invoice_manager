// Module declarations for all business logic services
// Services handle the core operations of the application

pub mod customer_service;
pub mod invoice_service;
pub mod file_service;

// Re-export services for easier importing
pub use customer_service::CustomerService;
pub use invoice_service::InvoiceService;
pub use file_service::FileService;
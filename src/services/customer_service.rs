// Customer business logic service
// Handles all customer-related operations

use anyhow::Result;
use uuid::Uuid;
use std::collections::HashMap;

use crate::models::Customer;
use crate::services::FileService;

const CUSTOMERS_FILE: &str = "data/customers.json";

pub struct CustomerService {
    /// In-memory storage of customers, keyed by ID
    customers: HashMap<Uuid, Customer>,
}

impl CustomerService {
    /// Create a new customer service and load existing data
    pub fn new() -> Result<Self> {
        let customers: Vec<Customer> = FileService::load_from_json(CUSTOMERS_FILE)?;
        
        // Convert vector to HashMap for faster lookups
        let customers_map = customers.into_iter()
            .map(|customer| (customer.id, customer))
            .collect();

        Ok(Self {
            customers: customers_map,
        })
    }

    /// Add a new customer to the system
    pub fn add_customer(&mut self, name: String, email: String, phone: Option<String>) -> Result<Uuid> {
        let customer = Customer::new(name, email, phone);
        let customer_id = customer.id;
        
        self.customers.insert(customer_id, customer);
        self.save()?;
        
        Ok(customer_id)
    }

    /// Get a customer by ID
    pub fn get_customer(&self, id: &Uuid) -> Option<&Customer> {
        self.customers.get(id)
    }

    /// Get all customers as a vector
    pub fn get_all_customers(&self) -> Vec<&Customer> {
        self.customers.values().collect()
    }

    /// Find customers by email (useful for avoiding duplicates)
    pub fn find_by_email(&self, email: &str) -> Option<&Customer> {
        self.customers.values()
            .find(|customer| customer.email == email)
    }

    /// Save current customer data to file
    fn save(&self) -> Result<()> {
        let customers: Vec<&Customer> = self.customers.values().collect();
        FileService::save_to_json(&customers, CUSTOMERS_FILE)
    }

    /// Get the total number of customers
    pub fn count(&self) -> usize {
        self.customers.len()
    }
}
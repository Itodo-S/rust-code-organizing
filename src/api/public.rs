//! # Public API Submodule
//! 
//! This module contains public-facing API items.

// Public type
#[derive(Debug, Clone)]
pub struct PublicType {
    pub data: String,
}

impl PublicType {
    pub fn new(data: String) -> Self {
        PublicType { data }
    }

    pub fn get_data(&self) -> &str {
        &self.data
    }
}

// Public function
pub fn create_public_type(data: String) -> PublicType {
    PublicType::new(data)
}


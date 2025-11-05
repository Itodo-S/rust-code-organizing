// Public struct (even though it's in "internal" module)
#[derive(Debug)]
pub struct InternalHelper {
    pub helper_data: String,
}

impl InternalHelper {
    pub fn new(helper_data: String) -> Self {
        InternalHelper { helper_data }
    }

    // Private method
    fn process_data(&self) -> String {
        format!("Processed: {}", self.helper_data)
    }

    // Public method that uses private method
    pub fn get_processed(&self) -> String {
        self.process_data()
    }
}

// Private function - can only be used within this module
fn internal_processing(data: &str) -> String {
    data.to_uppercase()
}

// Public function that uses private function
pub fn process_internal(data: &str) -> String {
    internal_processing(data)
}


// Declare submodules
pub mod public;
pub mod internal;

// Public function in the api module
pub fn public_function() -> String {
    String::from("This is a public API function")
}

// Public struct in the api module
#[derive(Debug)]
pub struct PublicStruct {
    pub value: String,
}

impl PublicStruct {
    pub fn new(value: String) -> Self {
        PublicStruct { value }
    }
}

// Re-export items from submodules
pub use public::PublicType;
pub use internal::InternalHelper;


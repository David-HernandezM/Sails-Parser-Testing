#![no_std]

use sails_rs::prelude::*;

struct Counter(());

impl Counter {
    pub fn create() -> Self {
        Self(())
    }
}

#[sails_rs::service]
impl Counter {
    // Service's method (command)
    #[export]
    pub fn do_something(&mut self) -> String {
        sails_rs::gstd::debug!("Call `do_something`");
        "Hello from Counter!".to_string()
    }
}

#[derive(Default)]
pub struct Program(());

#[sails_rs::program]
impl Program {
    // Program's constructor
    pub fn create() -> Self {
        Self(())
    }

    // Exposed service
    pub fn counter(&self) -> Counter {
        Counter::create()
    }
}
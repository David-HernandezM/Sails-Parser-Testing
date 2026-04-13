use ::counter_client::{CounterClient as _, CounterClientCtors as _, counter::*};
use sails_rs::{client::*, gtest::*, prelude::*};

const ACTOR_ID: u64 = 42;

#[tokio::test]
async fn do_something_works() {
    // Create Sails Env
    let (env, program_code_id) = create_env();

    let program = env
        .deploy::<::counter_client::CounterClientProgram>(program_code_id, b"salt".to_vec())
        .create() // Call program's constructor
        .await
        .unwrap();

    let mut service_client = program.counter();

    let result = service_client
        .do_something() // Call service's method
        .await
        .unwrap();

    assert_eq!(result, "Hello from Counter!".to_string());
}

fn create_env() -> (GtestEnv, CodeId) {
    let system = System::new();
    system.init_logger_with_default_filter("gwasm=debug,gtest=info,sails_rs=debug");
    system.mint_to(ACTOR_ID, 1_000_000_000_000_000);
    // Submit program code into the system
    let code_id = system.submit_code(::counter::WASM_BINARY);

    // Create an Env instance for the System and set the block run mode to Next
    let env = GtestEnv::new(system, ACTOR_ID.into());
    (env, code_id)
}

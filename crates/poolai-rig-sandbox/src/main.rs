//! RS27-3 sandbox: one rig-core agent against a local provider, to compare
//! rig's provider/tool traits with OmniRouter. Measurement only - no
//! production wiring, exact pins. Verdict: docs/development/RS27_RIG_SANDBOX_VERDICT.md.

use rig_agent::test_utils::MockAddTool;
use rig_agent::AgentBuilder;
use rig_core::test_utils::{MockCompletionModel, MockTurn};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Local provider: rig-core's scripted mock wire (no network, no model).
    // Turn 1 asks for the `add` tool, turn 2 answers with the final text.
    let model = MockCompletionModel::from_turns([
        MockTurn::tool_call("c1", "add", rig_core::serde_json::json!({"x": 2, "y": 3})),
        MockTurn::text("The sum is 5."),
    ]);

    let agent = AgentBuilder::new(model)
        .preamble("You are a sandbox agent.")
        .tool(MockAddTool)
        .default_max_turns(4)
        .build();

    let response = agent.prompt("What is 2 + 3?").await?;
    println!("output: {}", response.output());
    println!("usage: {:?}", response.usage());
    println!("transcript messages: {}", response.messages().len());
    Ok(())
}

use lingshu_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = SdkAgent::builder("openai/gpt-4o-mini")?
        .max_iterations(10)
        .build()?;

    let reply = agent.chat("Say hello in one short sentence.").await?;
    println!("Reply: {reply}");
    Ok(())
}

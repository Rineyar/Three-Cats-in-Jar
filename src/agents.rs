use rig::{Agent, Model, providers::openai::wire::OpenAiWire, tool::DynamicTool};


fn create_model() -> Model<OpenAiWire>
{
    use std::env::var;

    use rig::providers::openai::OpenAIConfig;

    OpenAIConfig::new(var("API_KEY").expect("Отсутствует API_KEY"))
    .with_base_url(var("URL").expect("Отсутствует URL"))
    .client().completion(var("MODEL").expect("Отсутствует MODEL"))
}

fn create_master(model: Model<OpenAiWire>, players: Vec<DynamicTool>) -> Agent
{
    use rig::AgentBuilder;

    AgentBuilder::new(model)
    .name("Game Master")
    .description("Ruler of this dungeon")
    .preamble(include_str!("../mds/master_sp.md"))
    .default_max_turns(256)
    .dynamic_tools(players)
    .build()
}
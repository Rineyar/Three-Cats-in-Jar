use rig::{Agent, Model, AgentBuilder, providers::openai::wire::OpenAiWire, tool::DynamicTool};

fn create_model() -> Model<OpenAiWire>
{
    use std::env::var;

    use rig::providers::openai::OpenAIConfig;

    OpenAIConfig::new(var("API_KEY").expect("Отсутствует API_KEY"))
    .with_base_url(var("URL").expect("Отсутствует URL"))
    .client().completion(var("MODEL").expect("Отсутствует MODEL"))
}

fn create_player1(model: Model<OpenAiWire>) -> DynamicTool
{
    AgentBuilder::new(model)
    .name("Player 1")
    .description("First player in this dungeon")
    .preamble(include_str!("../mds/player1_sp.md"))
    .default_max_turns(1)
    //.temperature()
    .build()
    .into_tool().expect("Имя игрока не задано")
}

fn create_player2(model: Model<OpenAiWire>) -> DynamicTool
{
    AgentBuilder::new(model)
    .name("Player 2")
    .description("Second player in this dungeon")
    .preamble(include_str!("../mds/player2_sp.md"))
    .default_max_turns(1)
    //.temperature()
    .build()
    .into_tool().expect("Имя игрока не задано")
}

fn create_player3(model: Model<OpenAiWire>) -> DynamicTool
{
    AgentBuilder::new(model)
    .name("Player 3")
    .description("Third player in this dungeon")
    .preamble(include_str!("../mds/player3_sp.md"))
    .default_max_turns(1)
    //.temperature()
    .build()
    .into_tool().expect("Имя игрока не задано")
}

fn create_scriber(model: Model<OpenAiWire>) -> Agent
{
    AgentBuilder::new(model)
    .name("Scriber")
    .description("Unseen eye in this dungeon")
    .preamble(include_str!("../mds/scriber_sp.md"))
    .default_max_turns(1)
    .build()
}

fn create_master(model: Model<OpenAiWire>, players: Vec<DynamicTool>) -> Agent
{
    AgentBuilder::new(model)
    .name("Game Master")
    .description("Ruler of this dungeon")
    .preamble(include_str!("../mds/master_sp.md"))
    .default_max_turns(256)
    .dynamic_tools(players)
    .build()
}

pub(super) fn collect_agents() -> (Agent, Agent)
{
    let model: Model<OpenAiWire> = create_model();

    let master: Agent = create_master(model.clone(), vec![create_player1(model.clone()), create_player2(model.clone()), create_player3(model.clone())]);

    let scriber: Agent = create_scriber(model);

    (master, scriber)
}

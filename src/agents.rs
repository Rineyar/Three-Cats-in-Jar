use std::env::var;

use tokio::time::{Duration, timeout};

use rig::{Agent, AgentBuilder, Model, message::Message, model::ModelList, providers::openai::{OpenAIConfig, Route, wire::OpenAiWire}, run::{PromptError, PromptResponse}, wasm_compat::WasmCompatSend};

pub(super) struct AgentWithMemory
{
    agent: Agent,
    memory: Vec<Message>
}

impl AgentWithMemory
{
    fn new(agent: Agent) -> Self
    {
        Self { agent, memory: Vec::with_capacity(16) }
    }

    pub(super) async fn prompt(&mut self, prompt: impl Into<Message> + WasmCompatSend) -> Result<PromptResponse, PromptError>
    {
        self.agent.chat(prompt, &mut self.memory).await
    }
}

async fn create_model() -> Model<OpenAiWire>
{
    let client = OpenAIConfig::new(var("API_KEY").expect("Отсутствует API_KEY"))
    .with_base_url(var("URL").expect("Отсутствует URL"))
    .with_route(Route::Chat)
    .client();

    let models: ModelList = timeout(Duration::from_secs(5), client.list_models()).await.expect("Время вышло").expect("Связи нет");

    for model in models
    {
        println!("{}", model.display_name());
    }

    client.completion(var("MODEL").expect("Отсутствует MODEL"))
}

static BOOK: &str = include_str!("../mds/book.md");

fn create_player1(model: Model<OpenAiWire>) -> AgentWithMemory
{
    AgentWithMemory::new(AgentBuilder::new(model)
    .name("Player 1")
    .description("First player in this dungeon")
    .preamble(include_str!("../mds/player1_sp.md"))
    .context(BOOK)
    .default_max_turns(1)
    //.temperature()
    .build())
}

fn create_player2(model: Model<OpenAiWire>) -> AgentWithMemory
{
    AgentWithMemory::new(AgentBuilder::new(model)
    .name("Player 2")
    .description("Second player in this dungeon")
    .preamble(include_str!("../mds/player2_sp.md"))
    .context(BOOK)
    .default_max_turns(1)
    //.temperature()
    .build())
}

fn create_player3(model: Model<OpenAiWire>) -> AgentWithMemory
{
    AgentWithMemory::new(AgentBuilder::new(model)
    .name("Player 3")
    .description("Third player in this dungeon")
    .preamble(include_str!("../mds/player3_sp.md"))
    .context(BOOK)
    .default_max_turns(1)
    //.temperature()
    .build())
}

fn create_scriber(model: Model<OpenAiWire>) -> AgentWithMemory
{
    AgentWithMemory::new(AgentBuilder::new(model)
    .name("Scriber")
    .description("Unseen eye in this dungeon")
    .preamble(include_str!("../mds/scriber_sp.md"))
    .context(BOOK)
    .default_max_turns(1)
    .build())
}

fn create_master(model: Model<OpenAiWire>) -> AgentWithMemory
{
    use super::wraps::CallPlayer;

    AgentWithMemory::new(AgentBuilder::new(model)
    .name("Game Master")
    .description("Ruler of this dungeon")
    .preamble(include_str!("../mds/master_sp.md"))
    .context(BOOK)
    .default_max_turns(256)
    .tool(CallPlayer)
    .build())
}

pub(super) async fn collect_agents() -> (AgentWithMemory, AgentWithMemory, [AgentWithMemory; 3])
{
    let model: Model<OpenAiWire> = create_model().await;

    let players: [AgentWithMemory; 3] = [create_player1(model.clone()), create_player2(model.clone()), create_player3(model.clone())];

    let scriber: AgentWithMemory = create_scriber(model.clone());

    let master: AgentWithMemory = create_master(model);

    (master, scriber, players)
}

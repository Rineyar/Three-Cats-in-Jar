use rig::{Agent, Model, providers::openai::wire::OpenAiWire};


fn create_model() -> Model<OpenAiWire>
{
    use std::env::var;

    use rig::providers::openai::OpenAIConfig;

    OpenAIConfig::new(var("API_KEY").expect("Отсутствует API_KEY"))
    .with_base_url(var("URL").expect("Отсутствует URL"))
    .client().completion(var("MODEL").expect("Отсутствует MODEL"))
}

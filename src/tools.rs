use crate::{PLAYERS, SCROLL};
use super::AgentWithMemory;

use std::error::Error;

use rig::run::PromptResponse;

pub(super) async fn call_player(player_id: usize, message: String) -> Result<String, Box<dyn Error>>
{
    let response: PromptResponse =
    {
        let player: &mut AgentWithMemory = &mut PLAYERS.get().expect("Произошёл вызов игрока, когда того не существует")
        .lock().expect("Ошибка в Mutex")[player_id];
    
        player.prompt(message).await?
    };

    {
        SCROLL.lock().expect("Ошибка в Mutex").push_back(response.output());
    }
    
    return Ok(response.output());
}

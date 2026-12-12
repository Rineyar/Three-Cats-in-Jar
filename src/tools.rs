use crate::{PLAYERS, SCROLL};
use super::AgentWithMemory;

use rig::run::{PromptError, PromptResponse};

pub(super) async fn call_player(player_id: usize, message: String) -> Result<String, PromptError>
{
    {
        SCROLL.lock().expect("Ошибка в Mutex").push_back(format!("DM to P{}:\n{}", player_id, &message));
    }

    let response: PromptResponse =
    {
        let player: &mut AgentWithMemory = &mut PLAYERS.get().expect("Произошёл вызов игрока, когда того не существует")
        .lock().await[player_id];
    
        player.prompt(message).await?
    };

    {
        SCROLL.lock().expect("Ошибка в Mutex").push_back(format!("P{} to DM:\n{}", player_id, response.output()));
    }
    
    return Ok(response.output());
}

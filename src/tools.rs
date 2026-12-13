use crate::{PLAYERS, SENDER};
use super::AgentWithMemory;

use rig::run::{PromptResponse};

pub(super) async fn call_player(player_id: usize, message: String) -> Result<String, &'static str>
{
    SENDER.get().expect("Ошибка инициализации канала связи").send(Some(format!("DM to P{}:\n{}", player_id, &message))).expect("Канал связи упал");

    if player_id <= 0 || player_id > 3
    {
        return Err("Wrong player id. Id must be in [1;3]");
    }

    let response: PromptResponse =
    {
        let player: &mut AgentWithMemory = &mut PLAYERS.get().expect("Произошёл вызов игрока, когда того не существует")
        .lock().await[player_id.wrapping_sub(1)];
    
        player.prompt(message).await.expect("Игрок дал дуба")
    };

    SENDER.get().expect("Ошибка инициализации канала связи").send(Some(format!("P{} to DM:{}", player_id, response.output()))).expect("Канал связи упал");
    
    return Ok(response.output());
}

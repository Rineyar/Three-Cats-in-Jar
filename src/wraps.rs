use rig::{rig_tool};

#[rig_tool(
    name = "Call_Player",
    description = "",
    params(
        player_id = "",
        message = ""
    )
)]
pub(super) async fn call_player(player_id: usize, message: String) -> Result<String, !>
{
    use super::tools;

    Ok(tools::call_player(player_id, message).await)
}

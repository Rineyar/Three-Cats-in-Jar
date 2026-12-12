use rig::{rig_tool, tool::ToolExecutionError};

#[rig_tool(
    name = "Call_Player",
    description = "",
    params(
        player_id = "",
        message = ""
    )
)]
pub(super) async fn call_player(player_id: usize, message: String) -> Result<String, ToolExecutionError>
{
    use super::tools;

    tools::call_player(player_id, message).await.map_err(ToolExecutionError::invalid_args)
}

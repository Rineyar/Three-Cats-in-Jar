mod agents;
use agents::{AgentWithMemory, collect_agents};
mod tools;
mod wraps;

use std::{collections::VecDeque, sync::{LazyLock, Mutex, OnceLock}};

use tokio;

pub(crate) static PLAYERS: OnceLock<tokio::sync::Mutex<[AgentWithMemory; 3]>> = OnceLock::new();
pub(crate) static SCROLL: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::with_capacity(256)));

#[tokio::main]
async fn main()
{
    let (master, scriber, players) = collect_agents();

    match PLAYERS.set(tokio::sync::Mutex::new(players))
    {
        Ok(()) => {}
        Err(_err) =>
        {
            unreachable!("Ошибка определения игроков");
        }
    }

    

}
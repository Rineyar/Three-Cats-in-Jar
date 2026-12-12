mod agents;
use agents::{AgentWithMemory, collect_agents};
mod tools;
mod wraps;

use std::{collections::VecDeque, sync::{LazyLock, Mutex, OnceLock, TryLockError}, thread::{self, JoinHandle}};

use tokio;

use rig::run::PromptResponse;

pub(crate) static PLAYERS: OnceLock<tokio::sync::Mutex<[AgentWithMemory; 3]>> = OnceLock::new();
pub(crate) static SCROLL: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::with_capacity(256)));

#[tokio::main]
async fn main()
{
    let (mut master, mut scriber, players) = collect_agents();

    match PLAYERS.set(tokio::sync::Mutex::new(players))
    {
        Ok(()) => {}
        Err(_err) =>
        {
            unreachable!("Ошибка определения игроков");
        }
    }

    let scriber_handle = thread::spawn(async move ||
    {
        loop
        {
            let note: String = match SCROLL.try_lock()
            {
                Ok(mut scroll) =>
                {
                    match scroll.pop_front()
                    {
                        Some(note) => note, 
                        None => continue
                    }
                }

                Err(TryLockError::WouldBlock) => { continue; }

                Err(TryLockError::Poisoned(err)) =>
                {
                    panic!("Ошибка Mutex - {:?}", err);
                }
            };

            let response: PromptResponse = scriber.prompt(note).await.expect("Писарь дал дуба");


        }
    });

    let response: PromptResponse = master.prompt("").await.expect("Мастер дуба дал");

    
}
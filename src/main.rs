mod agents;
use agents::{AgentWithMemory, collect_agents};
mod tools;
mod wraps;

use std::{collections::VecDeque, fs::File, io::{BufWriter, Write}, sync::{LazyLock, Mutex, OnceLock, TryLockError, mpsc::{TryRecvError, channel}}, thread, time::{Instant, SystemTime, UNIX_EPOCH}};

use tokio;

use rig::run::PromptResponse;

pub(crate) static PLAYERS: OnceLock<tokio::sync::Mutex<[AgentWithMemory; 3]>> = OnceLock::new();

pub(crate) static SCROLL: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::with_capacity(256)));

#[tokio::main]
async fn main()
{
    let time_start: Instant = Instant::now();

    dotenvy::dotenv().ok();

    let (mut master, mut scriber, players) = collect_agents();

    match PLAYERS.set(tokio::sync::Mutex::new(players))
    {
        Ok(()) => {}
        Err(_err) =>
        {
            unreachable!("Ошибка определения игроков");
        }
    }

    let (tx, rx) = channel::<()>();

    let scriber_handle: thread::JoinHandle<_> = thread::spawn(async move ||
    {
        let mut file: BufWriter<File> = BufWriter::new(File::create_new(format!("./out/run_{}.md", SystemTime::now().duration_since(UNIX_EPOCH).expect("Времени нет").as_secs())).expect("Ошибка создания файла"));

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

            file.write_all(response.output().as_bytes()).expect("Ошибка записи");

            match rx.try_recv()
            {
                Ok(()) => 
                {
                    let response: PromptResponse = scriber.prompt("Сцена завершена. Сформируй итоговый вывод на основе всей истории действий.").await.expect("Писарь дал дуба");

                    file.write_all(response.output().as_bytes()).expect("Ошибка записи");

                    break;
                }

                Err(TryRecvError::Empty) => continue,

                Err(TryRecvError::Disconnected) =>
                {
                    panic!("Ошибка принятия стопора");
                }
            }
        }

        file.flush().expect("Ошибка залива в файл");
    });

    let response: PromptResponse = master.prompt(include_str!("../mds/start.md")).await.expect("Мастер дуба дал");

    println!("{}", response.output());

    tx.send(()).expect("Ошибка отправки стопора");

    scriber_handle.join().expect("Ошибка присоединения потока").await;

    println!("{:?}", time_start.elapsed());
}

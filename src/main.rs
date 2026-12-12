mod agents;
use agents::{AgentWithMemory, collect_agents};
mod tools;
mod wraps;

use std::{collections::VecDeque, fs::File, io::{BufWriter, Write}, sync::{LazyLock, Mutex, OnceLock, TryLockError, mpsc::{TryRecvError, channel}}, time::{Instant, SystemTime, UNIX_EPOCH}};

use tokio;

use rig::run::PromptResponse;

pub(crate) static PLAYERS: OnceLock<tokio::sync::Mutex<[AgentWithMemory; 3]>> = OnceLock::new();

pub(crate) static SCROLL: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::with_capacity(256)));

#[tokio::main]
async fn main()
{
    let time_start: Instant = Instant::now();

    dotenvy::dotenv().ok();

    println!("Модели собраны - {:?}", time_start.elapsed());

    let (mut master, mut scriber, players) = collect_agents();

    match PLAYERS.set(tokio::sync::Mutex::new(players))
    {
        Ok(()) => {}
        Err(_err) =>
        {
            unreachable!("Ошибка определения игроков");
        }
    }

    println!("Игроки загружены - {:?}", time_start.elapsed());

    let (tx, rx) = channel::<()>();

    let scriber_handle: tokio::task::JoinHandle<()>= tokio::spawn(async move
    {
        let mut file: BufWriter<File> = BufWriter::new(File::create_new(format!("./out/run_{}.md", SystemTime::now().duration_since(UNIX_EPOCH).expect("Времени нет").as_secs())).expect("Ошибка создания файла"));

        loop
        {
            match rx.try_recv()
            {
                Ok(()) => 
                {
                    let response: PromptResponse = scriber.prompt("Сцена завершена. Сформируй итоговый вывод на основе всей истории действий.").await.expect("Писарь дал дуба");

                    file.write_all(response.output().as_bytes()).expect("Ошибка записи");

                    break;
                }

                Err(TryRecvError::Empty) => {},

                Err(TryRecvError::Disconnected) =>
                {
                    panic!("Ошибка принятия стопора");
                }
            }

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
        }

        file.flush().expect("Ошибка залива в файл");
    });

    println!("Поток с писарем создан и мастер загружен - {:?}", time_start.elapsed());

    let response: PromptResponse = master.prompt(include_str!("../mds/start.md")).await.expect("Мастер дуба дал");

    println!("{}", response.output());

    tx.send(()).expect("Ошибка отправки стопора");

    scriber_handle.await.expect("Ошибка присоединения потока");

    println!("{:?}", time_start.elapsed());
}

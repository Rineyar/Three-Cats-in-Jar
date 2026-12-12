mod agents;
use agents::{AgentWithMemory, collect_agents};
mod tools;
mod wraps;

use std::{collections::VecDeque, fs::File, io::{BufWriter, Write}, sync::{LazyLock, Mutex, OnceLock, TryLockError, mpsc::{TryRecvError, channel}}, time::{Instant, SystemTime, UNIX_EPOCH}};

use tokio;

use rig::run::PromptResponse;

pub(crate) static PLAYERS: OnceLock<tokio::sync::Mutex<[AgentWithMemory; 3]>> = OnceLock::new();

pub(crate) static SCROLL: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::with_capacity(256)));

pub(crate) static TIME_SYS: LazyLock<u64> = LazyLock::new(|| SystemTime::now().duration_since(UNIX_EPOCH).expect("Времени нет").as_secs());

#[tokio::main]
async fn main()
{
    let time_start: Instant = Instant::now();

    dotenvy::dotenv().ok();

    println!("Модели собраны - {:?}", time_start.elapsed());

    let (mut master, mut scriber, players) = collect_agents().await;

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
        let mut file: BufWriter<File> = BufWriter::new(File::create_new(format!("./out/run_{}.md", *TIME_SYS)).expect("Ошибка создания файла"));
        let mut file_raw: BufWriter<File> = BufWriter::new(File::create_new(format!("./out/run-raw_{}.md", *TIME_SYS)).expect("Ошибка создания файла"));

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
                        Some(note) => 
                        {
                            file_raw.write_all(note.as_bytes()).expect("Ошибка записи");

                            note
                        } 

                        None => { continue; }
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
        file_raw.flush().expect("Ошибка залива в файл");
    });

    println!("Поток с писарем создан и мастер загружен - {:?}", time_start.elapsed());

    let response: PromptResponse = master.prompt(include_str!("../mds/start.md")).await.expect("Мастер дуба дал");

    println!("{}", response.output());

    tx.send(()).expect("Ошибка отправки стопора");

    scriber_handle.await.expect("Ошибка присоединения потока");

    println!("{:?}", time_start.elapsed());
}

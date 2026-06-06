use std::{
    fs::{self, File},
    io::BufReader,
};

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(name = "tarefas")]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    comando: Comandos,
}

#[derive(Subcommand, Debug)]
enum Comandos {
    /// Cria uma nova tarefa
    Adicionar {
        /// titulo da tarefa a ser criada
        #[arg(short, long)]
        titulo: String,
    },
    Listar,
    Concluir {
        id: u32,
    },
    Remover {
        id: u32,
    },
}

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct Data {
    last_id: u32,
    tasks: Vec<Task>,
}

impl Data {
    fn new() -> Self {
        Data {
            last_id: 0,
            tasks: vec![],
        }
    }
}

fn load_data(path: &str) -> Data {
    let data: Data = match File::open(path) {
        Ok(file) => {
            let file_metadata = file.metadata().unwrap();
            if file_metadata.len() == 0 {
                Data::new()
            } else {
                let reader = BufReader::new(file);
                serde_json::from_reader(reader).unwrap()
            }
        }
        Err(_) => Data::new(),
    };
    return data;
}

fn save_tasks(path: &str, data: &Data) {
    fs::write(path, serde_json::to_string(data).unwrap()).unwrap();
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    let file_path = "./data/dados.json";

    let mut data = load_data(file_path);

    match cli.comando {
        Comandos::Adicionar { titulo } => {
            let id = data.last_id + 1;
            let task = Task {
                id: id,
                title: titulo,
                done: false,
            };

            data.tasks.push(task);
            data.last_id = id;
            save_tasks(file_path, &data);
        }

        Comandos::Concluir { id } => {
            for task in &mut data.tasks {
                if task.id == id {
                    (*task).done = true
                }
            }
            save_tasks(file_path, &data);
        }

        Comandos::Listar => {
            println!("listando as tarefas cadastradas");
            for tarefa in &data.tasks {
                println!("------------------------------");
                println!("Id: {}", tarefa.id);
                println!("Titulo: {}", tarefa.title);
                println!("Concluida: {}", tarefa.done);
                println!("------------------------------");
            }
        }

        Comandos::Remover { id } => {
            data.tasks.retain(|item| item.id != id);
            save_tasks(file_path, &data);
        }
    }

    Ok(())
}

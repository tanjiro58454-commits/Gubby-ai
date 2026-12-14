use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

fn save_chat(history: &[Message]) -> io::Result<String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let filename = format!("gubby_chat_{}.txt", timestamp);

    let mut output = String::from("=== GUBBY AI CHAT LOG ===\n\n");

    for msg in history {
        if msg.role == "system" {
            continue;
        }
        let sender = if msg.role == "user" { "You" } else { "Gubby" };
        output.push_str(&format!("{}: {}\n\n", sender, msg.content));
    }

    fs::write(&filename, output)?;
    Ok(filename)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let system_prompt = fs::read_to_string("behavior.txt")
        .unwrap_or_else(|_| "You are Gubby, a bold motivational AI assistant.".to_string());

    let client = reqwest::Client::new();
    let model_name = "llama3.2";

    let mut chat_history = vec![Message {
        role: "system".to_string(),
        content: system_prompt,
    }];

    println!(
        "{}",
        "🔥 Gubby AI Ready! Commands: '/save' to save chat | 'exit' to quit"
            .green()
            .bold()
    );

    loop {
        print!("\n{} ", "You >".cyan().bold());
        io::stdout().flush()?;

        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input)?;
        let user_input = user_input.trim();

        if user_input.is_empty() {
            continue;
        }

        if user_input.eq_ignore_ascii_case("/save") {
            match save_chat(&chat_history) {
                Ok(file) => println!("{}", format!(" Chat saved to {}", file).yellow()),
                Err(e) => println!("{}", format!(" Failed to save chat: {}", e).red()),
            }
            continue;
        }

        if user_input.eq_ignore_ascii_case("exit") {
            if chat_history.len() > 1 {
                if let Ok(file) = save_chat(&chat_history) {
                    println!("{}", format!(" Auto-saved chat to {}", file).yellow());
                }
            }
            println!("{}", "Gubby > Stay unstoppable! Catch you later.".green());
            break;
        }

        chat_history.push(Message {
            role: "user".to_string(),
            content: user_input.to_string(),
        });

        let request_body = ChatRequest {
            model: model_name.to_string(),
            messages: chat_history
                .iter()
                .map(|m| Message {
                    role: m.role.clone(),
                    content: m.content.clone(),
                })
                .collect(),
            stream: false,
        };

        let res = client
            .post("http://localhost:11434/api/chat")
            .json(&request_body)
            .send()
            .await;

        match res {
            Ok(response) => {
                if let Ok(chat_res) = response.json::<ChatResponse>().await {
                    let reply = chat_res.message.content;
                    println!("\n{} {}", "Gubby >".green().bold(), reply);

                    chat_history.push(Message {
                        role: "assistant".to_string(),
                        content: reply,
                    });
                } else {
                    println!("{}", "Error: Invalid response from Ollama.".red());
                }
            }
            Err(_) => {
                println!(
                    "{}",
                    "Error: Ollama server is not running (check `ollama serve`).".red()
                );
            }
        }
    }

    Ok(())
}


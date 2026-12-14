mod chat_show;
mod load;
mod ui;

use chat_show::get_saved_chats;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use load::{load_chat, save_chat, Message};
use ratatui::{backend::CrosstermBackend, widgets::ListState, Terminal};
use serde::{Deserialize, Serialize};
use std::{fs, io, time::Duration};
use tokio::sync::mpsc;
use ui::{render_ui, AppScreen, AppState};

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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_prompt = fs::read_to_string("behavior.txt")
        .unwrap_or_else(|_| "You are Gubby, a bold motivational AI assistant.".to_string());

    let distros = ["Void Linux", "Arch Linux", "Kali Linux", "Ubuntu", "Debian", "Fedora", "Alpine Linux", "Manjaro"];
    let mut distro_state = ListState::default();
    distro_state.select(Some(0));
    let mut selected_distro = String::from("Unknown");

    let modes = [
        ("Casual Mode (Short 5-6 Line Code)", "gubby-casual:latest", "Active Mode: CASUAL MODE. Talk in 1-2 lines. Code max 5-6 lines."),
        ("Normal Mode (Minimal Detail)", "gubby-casual:latest", "Active Mode: NORMAL MODE. Keep answers minimal and to the point."),
        ("Deep Dive Mode (Max Detail)", "gubby-casual:latest", "Active Mode: DEEP DIVE MODE. Explain every detail to maximum limit."),
        ("Coder Expert Mode (Pro Code)", "gubby-coder:latest", "Active Mode: CODER EXPERT MODE. Write production-grade code."),
    ];
    let mut mode_state = ListState::default();
    mode_state.select(Some(0));
    let mut active_mode_name = String::from("Casual Mode");

    let mut screen = AppScreen::SelectDistro;
    let mut system_prompt = base_prompt.clone();
    let mut current_model = "gubby-casual:latest".to_string();
    let mut chat_history: Vec<Message> = Vec::new();
    let mut input = String::new();
    let mut status_msg = String::from("System Online");
    let mut is_loading = false;
    let mut saved_files = get_saved_chats().unwrap_or_default();

    let (tx, mut rx) = mpsc::channel::<Result<String, String>>(1);
    let client = reqwest::Client::new();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    loop {
        if let Ok(result) = rx.try_recv() {
            is_loading = false;
            match result {
                Ok(reply) => {
                    chat_history.push(Message { role: "assistant".to_string(), content: reply });
                    status_msg = "Response received".to_string();
                }
                Err(err) => status_msg = format!("Error: {}", err),
            }
        }

        terminal.draw(|f| {
            let mut app = AppState {
                screen: &screen,
                distros: &distros,
                distro_state: &mut distro_state,
                selected_distro: &selected_distro,
                modes: &modes,
                mode_state: &mut mode_state,
                active_mode_name: &active_mode_name,
                current_model: &current_model,
                chat_history: &chat_history,
                saved_files: &saved_files,
                input: &input,
                status_msg: &status_msg,
                is_loading,
            };
            render_ui(f, &mut app);
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match screen {
                    AppScreen::SelectDistro => match key.code {
                        KeyCode::Esc => break,
                        KeyCode::Down => distro_state.select(Some((distro_state.selected().unwrap_or(0) + 1) % distros.len())),
                        KeyCode::Up => {
                            let i = distro_state.selected().unwrap_or(0);
                            distro_state.select(Some(if i == 0 { distros.len() - 1 } else { i - 1 }));
                        }
                        KeyCode::Char(c) if ('1'..='8').contains(&c) => distro_state.select(Some((c as usize) - ('1' as usize))),
                        KeyCode::Enter => {
                            if let Some(idx) = distro_state.selected() {
                                selected_distro = distros[idx].to_string();
                                screen = AppScreen::SelectMode;
                            }
                        }
                        _ => {}
                    },
                    AppScreen::SelectMode => match key.code {
                        KeyCode::Esc => screen = AppScreen::SelectDistro,
                        KeyCode::Down => mode_state.select(Some((mode_state.selected().unwrap_or(0) + 1) % modes.len())),
                        KeyCode::Up => {
                            let i = mode_state.selected().unwrap_or(0);
                            mode_state.select(Some(if i == 0 { modes.len() - 1 } else { i - 1 }));
                        }
                        KeyCode::Char(c) if ('1'..='4').contains(&c) => mode_state.select(Some((c as usize) - ('1' as usize))),
                        KeyCode::Enter => {
                            if let Some(idx) = mode_state.selected() {
                                let (title, model, rule) = modes[idx];
                                active_mode_name = title.split(" (").next().unwrap_or(title).to_string();
                                current_model = model.to_string();
                                system_prompt = format!("{}\nOS: {}\n{}", base_prompt, selected_distro, rule);
                                if chat_history.is_empty() {
                                    chat_history.push(Message { role: "system".to_string(), content: system_prompt.clone() });
                                } else {
                                    chat_history[0].content = system_prompt.clone();
                                }
                                status_msg = format!("OS: {} | Mode: {}", selected_distro, active_mode_name);
                                screen = AppScreen::Chat;
                            }
                        }
                        _ => {}
                    },
                    AppScreen::Chat => match key.code {
                        KeyCode::Esc => {
                            if chat_history.len() > 1 {
                                let _ = save_chat(&chat_history);
                            }
                            break;
                        }
                        KeyCode::Char(c) => input.push(c),
                        KeyCode::Backspace => { input.pop(); }
                        KeyCode::Enter => {
                            let trimmed = input.trim().to_string();
                            input.clear();
                            if trimmed.is_empty() || is_loading { continue; }
                            if trimmed.eq_ignore_ascii_case("/mode") { screen = AppScreen::SelectMode; continue; }
                            if trimmed.eq_ignore_ascii_case("/save") {
                                match save_chat(&chat_history) {
                                    Ok(f) => { status_msg = format!("Saved: {}", f); saved_files = get_saved_chats().unwrap_or_default(); }
                                    Err(e) => status_msg = format!("Save error: {}", e),
                                }
                                continue;
                            }
                            if let Some(target) = trimmed.strip_prefix("/load ") {
                                let target = target.trim();
                                let filename = if let Ok(num) = target.parse::<usize>() {
                                    if num > 0 && num <= saved_files.len() { saved_files[num - 1].clone() }
                                    else { status_msg = "Invalid serial".to_string(); continue; }
                                } else { target.to_string() };
                                match load_chat(&filename, &system_prompt) {
                                    Ok(loaded) => { chat_history = loaded; status_msg = format!("Loaded: {}", filename); }
                                    Err(e) => status_msg = format!("Load error: {}", e),
                                }
                                continue;
                            }
                            chat_history.push(Message { role: "user".to_string(), content: trimmed });
                            is_loading = true;
                            status_msg = "Gubby is thinking...".to_string();
                            let (c, m, msgs, t) = (client.clone(), current_model.clone(), chat_history.clone(), tx.clone());
                            tokio::spawn(async move {
                                let body = ChatRequest { model: m, messages: msgs, stream: false };
                                match c.post("http://localhost:11434/api/chat").json(&body).send().await {
                                    Ok(r) => match r.json::<ChatResponse>().await {
                                        Ok(p) => { let _ = t.send(Ok(p.message.content)).await; }
                                        Err(_) => { let _ = t.send(Err("Invalid response".into())).await; }
                                    },
                                    Err(_) => { let _ = t.send(Err("Ollama offline".into())).await; }
                                }
                            });
                        }
                        _ => {}

                    },
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

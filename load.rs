use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

pub fn save_chat(history: &[Message]) -> io::Result<String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let filename = format!("gubby_chat_{}.json", timestamp);
    let json_data = serde_json::to_string_pretty(history)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    fs::write(&filename, json_data)?;
    Ok(filename)
}

pub fn load_chat(filename: &str, current_system_prompt: &str) -> io::Result<Vec<Message>> {
    let data = fs::read_to_string(filename)?;
    let mut loaded_history: Vec<Message> = serde_json::from_str(&data)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    if loaded_history.is_empty() || loaded_history[0].role != "system" {
        loaded_history.insert(
            0,
            Message {
                role: "system".to_string(),
                content: current_system_prompt.to_string(),
            },
        );
    }

    Ok(loaded_history)
}


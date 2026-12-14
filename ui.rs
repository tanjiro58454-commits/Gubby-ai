use crate::load::Message;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

pub enum AppScreen {
    SelectDistro,
    SelectMode,
    Chat,
}

pub struct AppState<'a> {
    pub screen: &'a AppScreen,
    pub distros: &'a [&'a str],
    pub distro_state: &'a mut ListState,
    pub selected_distro: &'a str,
    pub modes: &'a [(&'a str, &'a str, &'a str)],
    pub mode_state: &'a mut ListState,
    pub active_mode_name: &'a str,
    pub current_model: &'a str,
    pub chat_history: &'a [Message],
    pub saved_files: &'a [String],
    pub input: &'a str,
    pub status_msg: &'a str,
    pub is_loading: bool,
}

pub fn render_ui(f: &mut Frame, app: &mut AppState) {
    let banner_text = vec![
        Line::from(Span::styled(
            "  ██████╗ ██╗   ██╗██████╗ ██████╗ ██╗   ██╗     █████╗ ██╗",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ██╔════╝ ██║   ██║██╔══██╗██╔══██╗╚██╗ ██╔╝    ██╔══██╗██║",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ██║  ███╗██║   ██║██████╔╝██████╔╝ ╚████╔╝     ███████║██║",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ██║   ██║██║   ██║██╔══██╗██╔══██╗  ╚██╔╝      ██╔══██║██║",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ╚██████╔╝╚██████╔╝██████╔╝██████╔╝   ██║       ██║  ██║██║",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
    ];

    match app.screen {
        AppScreen::SelectDistro => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(7), Constraint::Min(10), Constraint::Length(3)])
                .split(f.area());

            let banner = Paragraph::new(banner_text)
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title(" Step 1/2: Environment "));
            f.render_widget(banner, chunks[0]);

            let items: Vec<ListItem> = app
                .distros
                .iter()
                .enumerate()
                .map(|(i, d)| ListItem::new(format!(" [{:02}]  {} ", i + 1, d)).style(Style::default().fg(Color::Cyan)))
                .collect();

            let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title(" Select Linux Distribution "))
                .highlight_style(Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD))
                .highlight_symbol("-> ");
            f.render_stateful_widget(list, chunks[1], app.distro_state);

            let footer = Paragraph::new(" [Up/Down] Move | [1-8] Quick Pick | [Enter] Next | [Esc] Exit ")
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title("Controls"));
            f.render_widget(footer, chunks[2]);
        }

        AppScreen::SelectMode => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(7), Constraint::Min(10), Constraint::Length(3)])
                .split(f.area());

            let banner = Paragraph::new(banner_text)
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title(format!(" Step 2/2: Mode | OS: {} ", app.selected_distro)));
            f.render_widget(banner, chunks[0]);

            let items: Vec<ListItem> = app
                .modes
                .iter()
                .enumerate()
                .map(|(i, (name, model, _))| {
                    ListItem::new(format!(" [{:02}]  {}  ({}) ", i + 1, name, model))
                        .style(Style::default().fg(Color::Magenta))
                })
                .collect();

            let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title(" Select Gubby AI Mode "))
                .highlight_style(Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD))
                .highlight_symbol("-> ");
            f.render_stateful_widget(list, chunks[1], app.mode_state);

            let footer = Paragraph::new(" [Up/Down] Move | [1-4] Quick Pick | [Enter] Start | [Esc] Back ")
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title("Controls"));
            f.render_widget(footer, chunks[2]);
        }

        AppScreen::Chat => {
            let main_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(7), Constraint::Min(8), Constraint::Length(3), Constraint::Length(3)])
                .split(f.area());

            let banner = Paragraph::new(banner_text)
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title(format!(
                    " OS: {} | Mode: {} | Model: {} ",
                    app.selected_distro, app.active_mode_name, app.current_model
                )));
            f.render_widget(banner, main_chunks[0]);

            let body = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
                .split(main_chunks[1]);

            let mut lines = Vec::new();
            for msg in app.chat_history {
                if msg.role == "system" {
                    continue;
                }
                let (prefix, color) = if msg.role == "user" {
                    ("You > ", Color::Cyan)
                } else {
                    ("Gubby > ", Color::Green)
                };
                lines.push(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(color).add_modifier(Modifier::BOLD)),
                    Span::raw(&msg.content),
                ]));
                lines.push(Line::from(""));
            }

            if app.is_loading {
                lines.push(Line::from(Span::styled("Gubby is thinking...", Style::default().fg(Color::Yellow))));
            }

            let chat_box = Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .block(Block::default().borders(Borders::ALL).title("Chat"));
            f.render_widget(chat_box, body[0]);

            let items: Vec<ListItem> = app
                .saved_files
                .iter()
                .enumerate()
                .map(|(i, file)| ListItem::new(format!("[{:02}] {}", i + 1, file)).style(Style::default().fg(Color::Yellow)))
                .collect();
            let sidebar = List::new(items).block(Block::default().borders(Borders::ALL).title("Saved Chats"));
            f.render_widget(sidebar, body[1]);

            let input_box = Paragraph::new(app.input)
                .block(Block::default().borders(Borders::ALL).title(format!(" Message ({}) ", app.status_msg)));
            f.render_widget(input_box, main_chunks[2]);

            let options = Paragraph::new(" [/mode] Switch Mode | [/save] Save | [/load 01] Load | [Esc] Exit ")
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title("Options"));
            f.render_widget(options, main_chunks[3]);
        }
    }
}


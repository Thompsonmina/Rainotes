use std::io::{self, stdout};
use std::time::{SystemTime, UNIX_EPOCH};

use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode, KeyModifiers},
        terminal::{
            disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
        },
        ExecutableCommand,
    },
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Paragraph, Wrap},
    Frame, Terminal,
};

const PALETTE: &[Color] = &[
    Color::Rgb(155, 89, 255),
    Color::Rgb(80, 160, 255),
    Color::Rgb(60, 210, 180),
    Color::Rgb(100, 220, 100),
    Color::Rgb(255, 215, 60),
    Color::Rgb(255, 130, 80),
    Color::Rgb(255, 90, 160),
];

const TEXT_PALETTE: &[Color] = &[
    Color::Rgb(255, 160, 160),
    Color::Rgb(255, 200, 130),
    Color::Rgb(240, 230, 120),
    Color::Rgb(150, 220, 150),
    Color::Rgb(130, 190, 255),
    Color::Rgb(180, 150, 255),
    Color::Rgb(255, 150, 210),
];

enum RainbowMode {
    Char,
    Word,
}

impl RainbowMode {
    fn label(&self) -> &'static str {
        match self {
            RainbowMode::Char => "Char",
            RainbowMode::Word => "Word",
        }
    }

    fn toggle(&self) -> RainbowMode {
        match self {
            RainbowMode::Char => RainbowMode::Word,
            RainbowMode::Word => RainbowMode::Char,
        }
    }
}

enum InputMode {
    Editing,
    Saving,
}

fn pick_color() -> Color {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    PALETTE[(secs as usize) % PALETTE.len()]
}

fn colored_by<'a>(text: &'a str, mode: &'a RainbowMode) -> Text<'a> {
    let mut lines = Vec::new();
    let mut palette_idx = 0usize;

    for line_str in text.split('\n') {
        let mut spans: Vec<Span> = Vec::new();

        match mode {
            RainbowMode::Char => {
                for c in line_str.chars() {
                    let color = TEXT_PALETTE[palette_idx % TEXT_PALETTE.len()];
                    palette_idx += 1;
                    spans.push(Span::styled(c.to_string(), Style::default().fg(color)));
                }
            }
            RainbowMode::Word => {
                let mut current_word = String::new();
                for c in line_str.chars() {
                    if c.is_whitespace() {
                        if !current_word.is_empty() {
                            let color = TEXT_PALETTE[palette_idx % TEXT_PALETTE.len()];
                            palette_idx += 1;
                            spans.push(Span::styled(current_word.clone(), Style::default().fg(color)));
                            current_word.clear();
                        }
                        spans.push(Span::raw(c.to_string()));
                    } else {
                        current_word.push(c);
                    }
                }
                if !current_word.is_empty() {
                    let color = TEXT_PALETTE[palette_idx % TEXT_PALETTE.len()];
                    palette_idx += 1;
                    spans.push(Span::styled(current_word, Style::default().fg(color)));
                }
            }
        }

        lines.push(Line::from(spans));
    }

    Text::from(lines)
}

struct App {
    text: String,
    accent: Color,
    rainbow_mode: RainbowMode,
    input_mode: InputMode,
    filename_input: String,
}

impl App {
    fn new() -> Self {
        Self {
            text: String::new(),
            accent: pick_color(),
            rainbow_mode: RainbowMode::Char,
            input_mode: InputMode::Editing,
            filename_input: String::new(),
        }
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let mut app = App::new();
    let mut should_quit = false;

    while !should_quit {
        terminal.draw(|frame| ui(frame, &app))?;
        should_quit = handle_events(&mut app)?;
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

fn handle_events(app: &mut App) -> io::Result<bool> {
    if event::poll(std::time::Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Press {
                match app.input_mode {
                    InputMode::Saving => match key.code {
                        KeyCode::Esc => {
                            app.filename_input.clear();
                            app.input_mode = InputMode::Editing;
                        }
                        KeyCode::Enter => {
                            let filename = app.filename_input.trim().to_string();
                            if !filename.is_empty() {
                                let path = if filename.ends_with(".txt") {
                                    filename.clone()
                                } else {
                                    format!("{}.txt", filename)
                                };
                                let _ = std::fs::write(&path, &app.text);
                            }
                            app.filename_input.clear();
                            app.input_mode = InputMode::Editing;
                        }
                        KeyCode::Char(c) => app.filename_input.push(c),
                        KeyCode::Backspace => { app.filename_input.pop(); }
                        _ => {}
                    },
                    InputMode::Editing => match key.code {
                        KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(true);
                        }
                        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.input_mode = InputMode::Saving;
                        }
                        KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.rainbow_mode = app.rainbow_mode.toggle();
                        }
                        KeyCode::Char(c) => app.text.push(c),
                        KeyCode::Enter => app.text.push('\n'),
                        KeyCode::Backspace => { app.text.pop(); }
                        _ => {}
                    },
                }
            }
        }
    }
    Ok(false)
}

fn ui(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(frame.size());

    let bar_style = Style::default()
        .fg(Color::Black)
        .bg(app.accent)
        .add_modifier(Modifier::BOLD);

    frame.render_widget(
        Paragraph::new("Rainnotes")
            .alignment(Alignment::Center)
            .style(bar_style),
        areas[0],
    );

    frame.render_widget(
        Paragraph::new(colored_by(&app.text, &app.rainbow_mode)).wrap(Wrap { trim: false }),
        areas[1],
    );

    let bottom = match app.input_mode {
        InputMode::Saving => Line::from(vec![
            Span::styled(" Save as: ", bar_style),
            Span::styled(app.filename_input.as_str(), bar_style),
            Span::styled("█", bar_style),
            Span::styled("  Esc to cancel ", bar_style),
        ]),
        InputMode::Editing => Line::from(vec![
            Span::styled(" Ctrl+ X: Exit ", bar_style),
            Span::raw("   "),
            Span::styled(" Ctrl+ S: Save ", bar_style),
            Span::raw("   "),
            Span::styled(
                format!(" Ctrl+ R: [{}] ", app.rainbow_mode.label()),
                bar_style,
            ),
        ]),
    };

    frame.render_widget(Paragraph::new(bottom), areas[2]);
}

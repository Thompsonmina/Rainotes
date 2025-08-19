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
    Color::Rgb(155, 89, 255),  // electric violet
    Color::Rgb(80, 160, 255),  // sky blue
    Color::Rgb(60, 210, 180),  // teal
    Color::Rgb(100, 220, 100), // lime green
    Color::Rgb(255, 215, 60),  // gold
    Color::Rgb(255, 130, 80),  // coral
    Color::Rgb(255, 90, 160),  // hot pink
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

fn pick_color() -> Color {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    PALETTE[(secs as usize) % PALETTE.len()]
}

fn colored_text(text: &str) -> Text {
    let mut lines = Vec::new();
    let mut idx = 0usize;

    for line_str in text.split('\n') {
        let spans: Vec<Span> = line_str
            .chars()
            .map(|c| {
                let color = TEXT_PALETTE[idx % TEXT_PALETTE.len()];
                idx += 1;
                Span::styled(c.to_string(), Style::default().fg(color))
            })
            .collect();
        lines.push(Line::from(spans));
    }

    Text::from(lines)
}

struct App {
    text: String,
    accent: Color,
}

impl App {
    fn new() -> Self {
        Self {
            text: String::new(),
            accent: pick_color(),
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
                match key.code {
                    KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(true);
                    }
                    KeyCode::Char(c) => app.text.push(c),
                    KeyCode::Enter => app.text.push('\n'),
                    KeyCode::Backspace => { app.text.pop(); }
                    _ => {}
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
        Paragraph::new(colored_text(&app.text)).wrap(Wrap { trim: false }),
        areas[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" Ctrl+ X: Exit ", bar_style),
        ])),
        areas[2],
    );
}

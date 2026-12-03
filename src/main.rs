use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute, terminal,
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Layout},
    style::Style,
    widgets::{Block, BorderType, Paragraph, Wrap},
};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        let window_size = terminal::size()?;

        if window_size.0 < 50 || window_size.1 < 15 {
            terminal.draw(|frame| window_size_err(frame, window_size))?;
        } else {
            terminal.draw(ui)?;
        }

        if event::poll(Duration::from_millis(100))?
            && let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
            && let KeyCode::Char('q') = k.code
        {
            break;
        }
    }

    terminal::disable_raw_mode()?;

    execute!(terminal.backend_mut(), terminal::LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui(frame: &mut Frame) {
    let area = frame
        .area()
        .centered_horizontally(Constraint::Length(50))
        .centered_vertically(Constraint::Length(15));

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().yellow());

    let inner_block_area = block.inner(area);

    let layout = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(inner_block_area);

    let body_area = layout[1].centered_vertically(Constraint::Length(1));

    let title = Paragraph::new("Welcome to my Ratatui Project")
        .alignment(Alignment::Center)
        .style(Style::new().yellow());

    let body = Paragraph::new("This is a centered block")
        .alignment(Alignment::Center)
        .style(Style::new().yellow());

    let footer = Paragraph::new("[q] Quit")
        .alignment(Alignment::Center)
        .style(Style::new().yellow());

    frame.render_widget(block, area);
    frame.render_widget(title, layout[0]);
    frame.render_widget(body, body_area);
    frame.render_widget(footer, layout[2]);
}

fn window_size_err(frame: &mut Frame, window_size: (u16, u16)) {
    let area = frame.area();

    let text = format!(
        "Your window size is too small. Minimum size is 50x15. Current window size: {}x{}.",
        window_size.0, window_size.1
    );

    let text = Paragraph::new(text)
        .alignment(Alignment::Center)
        .style(Style::new().red().bold())
        .wrap(Wrap { trim: true });

    frame.render_widget(text, area);
}

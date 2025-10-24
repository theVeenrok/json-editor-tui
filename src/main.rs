use color_eyre::Result;
use ratatui::{crossterm::event, widgets};

fn main() -> Result<()> {
    let mut terminal = ratatui::init();

    loop {
        terminal.draw(|frame| {
            frame.render_widget(widgets::Paragraph::new("JSON editor"), frame.area())
        })?;
        if let event::Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Char('q') => {break;}
                _ => {continue;}
            }
        }
    }

    ratatui::restore();
    Ok(())
}

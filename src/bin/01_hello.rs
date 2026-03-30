//! 最小の Ratatui 例: ターミナルの初期化・描画・キーで終了
//!
//! 公式 Quickstart に近いパターンです。`ratatui::init` / `restore` で端末を制御します。

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{DefaultTerminal, Frame};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                break;
            }
        }
    }
    Ok(())
}

fn render(frame: &mut Frame) {
    let area = frame.area();
    let block = ratatui::widgets::Block::bordered().title("01_hello");
    let paragraph =
        ratatui::widgets::Paragraph::new("Hello Ratatui!\n\nq または Esc で終了").block(block);
    frame.render_widget(paragraph, area);
}

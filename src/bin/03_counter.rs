//! 状態を持つ TUI: カウンタを + / - で変更し、q で終了
//!
//! `crossterm::event` でキーイベントを読み、アプリ状態を更新してから描画します。

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    let mut counter: i32 = 0;
    loop {
        let value = counter;
        terminal.draw(|f| render(f, value))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char('+') | KeyCode::Char('=') => {
                    counter = counter.saturating_add(1);
                }
                KeyCode::Char('-') | KeyCode::Char('_') => {
                    counter = counter.saturating_sub(1);
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, counter: i32) {
    let block = Block::bordered().title("03_counter");
    let text = format!(
        "カウンタ: {counter}\n\n+ または = で増やす\n- で減らす\nq または Esc で終了"
    );
    let paragraph = Paragraph::new(text).block(block);
    frame.render_widget(paragraph, frame.area());
}
